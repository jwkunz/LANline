//! SDR command & control + streaming server.
//!
//! Phase 1b: REST API + discovery beacon + device enumeration + a synthesized
//! audio pipeline (440 Hz `debug_tone` / silence) → Opus → per-session WebRTC.
//! The real SoapySDR DSP source replaces the synth in phase 1c.

use anyhow::{Context, Result};
use clap::Parser;
use lanline_server::config::Config;
use lanline_server::model::{Ports, RadioConfig};
use lanline_server::state::AppState;
use lanline_server::{
    adsb, ais, api, aprs, catalog, discovery, mdns, media, net, radio, registry, sessions, tls,
};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,lanline_server=debug".into()),
        )
        .init();

    let config = Config::parse();
    let scheme = tls::scheme(&config);
    if tls::enabled(&config) {
        tls::install_crypto_provider();
    }

    // --- ports -----------------------------------------------------------
    let (tcp, c2_port) = net::bind_tcp(config.bind, config.c2_port)?;

    let advertised_host = config.advertise_host.unwrap_or_else(|| {
        net::primary_ipv4()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
    });

    // --- device --------------------------------------------------------
    let registry = Arc::new(registry::DeviceRegistry::new());
    registry.select_auto(config.device.as_deref());

    // --- radio config + pipeline -------------------------------------
    let radio_cfg = Arc::new(Mutex::new(RadioConfig::default_noaa()));
    {
        let mut radio = radio_cfg.lock().unwrap();
        if config.debug_tone {
            radio.mode = "debug_tone".to_string();
            radio.mode_params = catalog::default_mode_params("debug_tone");
            tracing::info!("starting in debug-tone mode (no SDR required)");
        }
        if let Some(dev) = registry.selected() {
            radio.tuner.device_id = Some(dev.id);
        }
        radio.tuner.freq_correction_ppm = config.freq_correction_ppm;
    }
    check_voice_features(&config)?;
    let voice = lanline_server::voice::VoiceShared::new(&config);
    let radio_mgr = radio::RadioManager::new(
        radio_cfg.clone(),
        registry.clone(),
        config.dump_wav.clone(),
        config.iq_dir.clone().unwrap_or_else(|| std::path::PathBuf::from(".")),
        config.enable_tx,
        voice,
    );
    if config.enable_tx {
        tracing::warn!(
            "transmit ENABLED (--enable-tx) — this server will key a real transmitter on request"
        );
    }
    if radio_mgr.tts_enabled() {
        tracing::info!("tts ENABLED — POST /api/v1/radio/tx/say synthesizes speech on the air");
    }

    // --- sessions + media ------------------------------------------
    let sessions = Arc::new(sessions::SessionStore::new(
        config.heartbeat_s,
        config.session_ttl_s(),
        config.max_sessions,
    ));
    let (webrtc, audio_out) = media::WebrtcEngine::new(
        config.bind,
        config.audio_out_port,
        advertised_host,
        radio_mgr.clone(),
        sessions.clone(),
    )
    .await?;
    let audio_in = net::pick_udp_port(config.bind, config.audio_in_port)?;
    let beast = adsb::beast::serve(config.bind, config.beast_port, radio_mgr.adsb().beast_tx.clone());
    let ais_nmea =
        ais::nmea::serve(config.bind, config.ais_nmea_port, radio_mgr.ais().nmea_tx.clone());
    let aprs = aprs::feed::serve(config.bind, config.aprs_port, radio_mgr.aprs().feed_tx.clone());
    let ports = Ports { c2: c2_port, audio_out, audio_in, beast, ais_nmea, aprs };

    let state = AppState::new(
        config.clone(),
        ports,
        advertised_host,
        registry.clone(),
        sessions.clone(),
        radio_cfg,
        radio_mgr.clone(),
        webrtc.clone(),
    );

    if config.debug_tone {
        radio_mgr.start();
        state.radio.lock().unwrap().running = true;
    }

    // --- background tasks -------------------------------------------
    {
        let sessions = sessions.clone();
        let webrtc = webrtc.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(5));
            loop {
                tick.tick().await;
                for id in sessions.reap() {
                    webrtc.close(id).await;
                    tracing::debug!("reaped session {id}");
                }
            }
        });
    }

    if !config.no_beacon {
        let beacon = discovery::Beacon::new(state.clone());
        tokio::spawn(beacon.run());
    }

    // mDNS: a browser can't hear the UDP beacon, so also advertise a
    // `<name>.local` address on the C2 port. Held until shutdown.
    let _mdns = match (config.no_mdns, advertised_host) {
        (false, IpAddr::V4(ip)) if !ip.is_loopback() => {
            mdns::spawn(&config.mdns_name, ip, ports.c2, state.server_id, scheme)
        }
        _ => None,
    };

    // --- serve -------------------------------------------------------
    tracing::info!(
        "listening: C2 {scheme}://{host}:{c2}  audio_out udp/{ao}  audio_in udp/{ai}  beast tcp/{be}  ais tcp/{an}  aprs tcp/{ap}  beacon udp/{bp}",
        host = advertised_host,
        c2 = ports.c2,
        ao = ports.audio_out,
        ai = ports.audio_in,
        be = ports.beast,
        an = ports.ais_nmea,
        ap = ports.aprs,
        bp = config.beacon_port,
    );
    let name_url = match (config.no_mdns, advertised_host) {
        (false, IpAddr::V4(ip)) if !ip.is_loopback() => {
            format!("  or  {scheme}://{}.local:{}/", config.mdns_name, ports.c2)
        }
        _ => String::new(),
    };
    tracing::info!(
        "web client: open {scheme}://{}:{}/{name_url}  — connects with nothing to type",
        advertised_host,
        ports.c2,
    );
    if !api::webui::bundled() {
        tracing::warn!(
            "web client: no bundle embedded — run `npm --prefix client/web run build` and rebuild"
        );
    }

    let app = api::router(state.clone());

    // Ctrl-C: stop the pipeline and close WebRTC peers before the HTTP server
    // finishes draining. `axum::serve` takes the shutdown future directly;
    // `axum_server` needs a `Handle`.
    if tls::enabled(&config) {
        let mats = tls::prepare(&config, &config.mdns_name)?;
        tracing::info!("tls: {}", mats.source);
        tracing::info!("tls: cert SHA-256 {}", mats.fingerprint_sha256);
        let rustls = axum_server::tls_rustls::RustlsConfig::from_pem(mats.cert_pem, mats.key_pem)
            .await
            .context("loading TLS cert/key")?;
        let handle = axum_server::Handle::new();
        tokio::spawn({
            let handle = handle.clone();
            let state = state.clone();
            async move {
                let _ = tokio::signal::ctrl_c().await;
                tracing::info!("shutdown: stopping pipeline and closing peers");
                state.webrtc.close_all().await;
                state.radio_mgr.stop();
                handle.graceful_shutdown(Some(Duration::from_secs(3)));
            }
        });
        axum_server::from_tcp_rustls(tcp, rustls)
            .handle(handle)
            .serve(app.into_make_service())
            .await?;
    } else {
        let listener = tokio::net::TcpListener::from_std(tcp)?;
        let shutdown = {
            let state = state.clone();
            async move {
                let _ = tokio::signal::ctrl_c().await;
                tracing::info!("shutdown: stopping pipeline and closing peers");
                state.webrtc.close_all().await;
                state.radio_mgr.stop();
            }
        };
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown)
            .await?;
    }
    Ok(())
}

/// A `--tts` / `--stt` flag set on a binary built without the matching feature
/// is a config error, not a silent no-op.
fn check_voice_features(config: &Config) -> Result<()> {
    if config.tts && !cfg!(feature = "tts") {
        anyhow::bail!("--tts set but this binary was built without the `tts` feature");
    }
    if config.stt && !cfg!(feature = "stt") {
        anyhow::bail!("--stt set but this binary was built without the `stt` feature");
    }
    Ok(())
}
