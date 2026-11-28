import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// Optional dev-server URL: set `lanline.devServerUrl=http://192.168.1.50:5173`
// in local.properties (or `-Planline.devServerUrl=...`) to load the live Vite
// server instead of the bundled assets.
val devServerUrl: String = run {
    val fromProp = (project.findProperty("lanline.devServerUrl") as String?)?.trim()
    if (!fromProp.isNullOrEmpty()) return@run fromProp
    val lp = rootProject.file("local.properties")
    if (lp.exists()) {
        Properties().apply { lp.inputStream().use { load(it) } }
            .getProperty("lanline.devServerUrl", "").trim()
    } else {
        ""
    }
}

// One version for the whole project: the VERSION file at the repository root.
val projectVersion = rootProject.file("../../VERSION").readText().trim()
val versionParts = projectVersion.split(".").map { it.toInt() }
val androidVersionCode = versionParts[0] * 10_000 + versionParts[1] * 100 + versionParts[2]

android {
    namespace = "land.lanline"
    compileSdk = 35

    defaultConfig {
        applicationId = "land.lanline"
        minSdk = 26
        targetSdk = 35
        versionCode = androidVersionCode
        versionName = projectVersion
        buildConfigField("String", "DEV_SERVER_URL", "\"$devServerUrl\"")
    }

    buildFeatures {
        buildConfig = true
        viewBinding = false
    }

    // Release signing comes from the environment (GitHub Actions secrets).
    // Without it, release builds are left unsigned.
    val releaseStoreFile = System.getenv("RELEASE_STORE_FILE")
    signingConfigs {
        if (!releaseStoreFile.isNullOrEmpty()) {
            create("release") {
                storeFile = file(releaseStoreFile)
                storePassword = System.getenv("RELEASE_STORE_PASSWORD")
                keyAlias = System.getenv("RELEASE_KEY_ALIAS")
                keyPassword = System.getenv("RELEASE_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("release")
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.activity:activity-ktx:1.9.3")
    implementation("androidx.webkit:webkit:1.12.1")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
}

// Builds the web client (../web) and mirrors its bundle into the APK assets
// before every build (Sync deletes stale files). Skip the npm steps with
// -PskipWebBuild to reuse an existing ../web/dist.
val webDir = rootProject.file("../web")
val npm = if (System.getProperty("os.name").startsWith("Windows")) "npm.cmd" else "npm"
val skipWebBuild = project.hasProperty("skipWebBuild")

val installWeb by tasks.registering(Exec::class) {
    workingDir = webDir
    commandLine(npm, "ci")
    onlyIf { !skipWebBuild && !webDir.resolve("node_modules").exists() }
}

val buildWeb by tasks.registering(Exec::class) {
    dependsOn(installWeb)
    workingDir = webDir
    commandLine(npm, "run", "build")
    onlyIf { !skipWebBuild }
}

val syncWebAssets by tasks.registering(Sync::class) {
    dependsOn(buildWeb)
    val dist = webDir.resolve("dist")
    from(dist)
    into(layout.projectDirectory.dir("src/main/assets/web"))
    doFirst {
        if (!dist.resolve("index.html").exists()) {
            throw GradleException("../web/dist is missing; build without -PskipWebBuild")
        }
    }
}

tasks.named("preBuild") {
    dependsOn(syncWebAssets)
}
