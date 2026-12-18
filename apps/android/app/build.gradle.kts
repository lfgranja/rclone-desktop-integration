plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "io.mmdv.rclone.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "io.mmdv.rclone"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        // Same per-install ABI filter as the provider: the AAR carries
        // several ABIs and the APK packages only the one under test.
        ndk {
            abiFilters += providers.gradleProperty("targetAbi").getOrElse("x86_64")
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

// The provider keeps the gomobile AAR compileOnly (it must not package the
// native library); the installable app is the module that does package it.
val gomobileAar = rootProject.layout.projectDirectory.file("provider/libs/gomobile.aar")

dependencies {
    implementation(project(":provider"))
    implementation(files(gomobileAar))
}

tasks.matching { it.name == "preBuild" }.configureEach {
    dependsOn(":provider:downloadGomobileAar")
}
