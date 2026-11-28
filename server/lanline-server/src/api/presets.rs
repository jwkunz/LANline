use crate::error::{ApiError, ApiResult};
use crate::model::{Preset, RadioConfig};
use crate::sessions::AuthedSession;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;

pub async fn list() -> Json<Vec<Preset>> {
    Json(crate::catalog::presets())
}

/// Apply a preset exactly as if its settings had been sent to `PATCH /radio`:
/// validated, stored, and brought into effect on a running pipeline. Tuner
/// settings the selected device cannot take (a preset names one radio's gain
/// stages) are left out.
pub async fn apply(
    State(st): State<AppState>,
    _auth: AuthedSession,
    Path(id): Path<String>,
) -> ApiResult<Json<RadioConfig>> {
    let preset = crate::catalog::presets()
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| ApiError::not_found(format!("no preset `{id}`")))?;

    let mut config = preset.config;
    if let Some(device) = st.registry.selected() {
        crate::registry::fit_preset_to_device(&mut config, &device);
    }
    super::radio::apply_config_patch(&st, config).map(Json)
}
