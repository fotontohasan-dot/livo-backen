plugins {
    id("com.android.application")
    kotlin("android")
}

// স্থায়ী signing key শুধু পরিবেশ থেকে (GitHub Secrets)। না থাকলে release APK সই ছাড়া হয়, ফোনে বসে না।
val keystore: String? = System.getenv("ANDROID_KEYSTORE_FILE")?.takeIf { it.isNotBlank() }

android {
    namespace = "net.bet420.smsbridge"
    compileSdk = 36
    defaultConfig {
        applicationId = "net.bet420.smsbridge"
        minSdk = 26
        targetSdk = 35
        versionCode = (System.getenv("APP_VERSION_CODE") ?: "1").toInt()
        versionName = "1.0.$versionCode"
        // অনুবাদ ইঞ্জিনের (ML Kit) native lib সব ABI-তে ধরলে APK ~৩০MB হয়ে যায়; মালিকের পেমেন্ট ফোন
        // সবই আধুনিক ৬৪-bit, তাই শুধু arm64-v8a রাখি — APK অনেক ছোট হয়, সার্ভারও সহজে রাখতে পারে।
        ndk { abiFilters.add("arm64-v8a") }
    }
    buildFeatures { buildConfig = true }
    testOptions { unitTests.isIncludeAndroidResources = true } // পাতার ছবি (ScreensTest)
    if (keystore != null) {
        signingConfigs.create("release") {
            storeFile = file(keystore)
            storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            keyAlias = "smsbridge"
            keyPassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            storeType = "PKCS12"
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.findByName("release")
        }
    }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    // SMS-এর অনুমতি Play Store-এ সীমিত; এই অ্যাপ শুধু মালিকের ফোনে সরাসরি বসে
    lint { abortOnError = true; checkReleaseBuilds = true; warningsAsErrors = false }
}
kotlin { compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) } }

dependencies {
    implementation(project(":core"))
    implementation("androidx.work:work-runtime:2.10.5")
    implementation("com.google.mlkit:translate:17.0.3")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.15.1")
}
