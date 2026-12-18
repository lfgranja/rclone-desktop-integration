import java.io.File
import java.net.URI
import java.security.MessageDigest

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "io.mmdv.rclone"
    compileSdk = 35

    defaultConfig {
        minSdk = 26
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // The AAR carries several ABIs; package only the one under test
        // (-PtargetAbi=arm64-v8a on a device, x86_64 on the emulator).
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
    testOptions {
        unitTests.isReturnDefaultValues = true
        unitTests.isIncludeAndroidResources = true
    }
}

val gomobileAar = layout.projectDirectory.file("libs/gomobile.aar")
val gomobileAarUrl =
    "https://github.com/lfgranja/rclone/releases/download/" +
        "v1.76.0-beta.10544.45a804510.001-vfs-file-status/gomobile-multi.aar"
val gomobileAarSha256 = "062f981a3dcf28697b55e80f99617cec188ed46f4cbcf12119dee3783c5e144b"

fun sha256(file: File): String {
    val digest = MessageDigest.getInstance("SHA-256")
    file.inputStream().use { input ->
        val buffer = ByteArray(1 shl 16)
        while (true) {
            val read = input.read(buffer)
            if (read <= 0) break
            digest.update(buffer, 0, read)
        }
    }
    return digest.digest().joinToString("") { "%02x".format(it.toInt() and 0xff) }
}

val downloadGomobileAar = tasks.register("downloadGomobileAar") {
    val target = gomobileAar.asFile
    inputs.property("url", gomobileAarUrl)
    inputs.property("sha256", gomobileAarSha256)
    outputs.file(target)
    doLast {
        if (target.exists() && sha256(target) == gomobileAarSha256) return@doLast
        target.parentFile.mkdirs()
        URI(gomobileAarUrl).toURL().openStream().use { input ->
            target.outputStream().use { output -> input.copyTo(output) }
        }
        check(sha256(target) == gomobileAarSha256) { "gomobile AAR checksum mismatch" }
    }
}

dependencies {
    compileOnly(files(gomobileAar))
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20231013")
    testImplementation("org.robolectric:robolectric:4.14.1")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test:runner:1.6.2")
    // The test APK is an application, so it may package the AAR native library.
    androidTestImplementation(files(gomobileAar))
}

tasks.named("preBuild") { dependsOn(downloadGomobileAar) }
