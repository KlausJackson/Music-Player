import java.util.Properties

plugins { id("com.android.application") }

val repo = rootDir.resolve("../..")

/** Android's name for each processor type, and Rust's. Choose with -Pabi=x86_64,arm64-v8a */
val targets = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "armeabi-v7a" to "armv7-linux-androideabi",
    "x86_64" to "x86_64-linux-android",
    "x86" to "i686-linux-android",
)
val abis = (findProperty("abi") as String? ?: "arm64-v8a").split(",")
val oldestAndroid = 26

android {
    namespace = "com.musicplayer"
    compileSdk = 36
    ndkVersion = "28.2.13676358"
    defaultConfig {
        applicationId = "com.musicplayer"
        minSdk = oldestAndroid
        targetSdk = 36
        // From app/Cargo.toml: 2.1.0 becomes 2001000, so updates install over older versions.
        val version = Regex("""(?m)^version = "(.+)"""").find(repo.resolve("app/Cargo.toml").readText())!!.groupValues[1]
        val (major, minor, patch) = version.split(".").map(String::toInt)
        versionName = version
        versionCode = major * 1_000_000 + minor * 1_000 + patch
        ndk { abiFilters += abis }
    }
    val keys = rootProject.file("keystore.properties")
    if (keys.exists()) {
        val key = Properties().apply { keys.inputStream().use(::load) }
        signingConfigs.create("release") {
            storeFile = rootProject.file(key.getProperty("storeFile"))
            storePassword = key.getProperty("storePassword")
            keyAlias = key.getProperty("keyAlias")
            keyPassword = key.getProperty("keyPassword")
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = true
            proguardFiles("rules.pro")
            // Without a key of your own, this PC's debug key: installs anywhere, but no app store takes it.
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }
}

dependencies { implementation(project(":slimui")) }

val sdk = androidComponents.sdkComponents
abis.forEach { abi ->
    val target = targets[abi] ?: error("Unknown abi “$abi”. Known: ${targets.keys}")
    val build = tasks.register<Exec>("cargo-$abi") {
        val ndk = sdk.ndkDirectory.get().asFile
        val host = ndk.resolve("toolchains/llvm/prebuilt").listFiles()!!.first()
        val exe = if (System.getProperty("os.name").startsWith("Windows")) ".cmd" else ""
        val clang = host.resolve("bin/${target.replace("armv7-", "armv7a-")}$oldestAndroid-clang")
        val name = target.replace('-', '_')
        workingDir = repo
        environment("ANDROID_NDK_HOME", ndk)
        environment("ANDROID_NDK_ROOT", ndk)
        environment("ANDROID_HOME", sdk.sdkDirectory.get().asFile)
        environment("CMAKE_GENERATOR", "Ninja")
        environment("CARGO_TARGET_${name.uppercase()}_LINKER", "$clang$exe")
        environment("CC_$name", "$clang$exe")
        environment("CXX_$name", "$clang++$exe")
        environment("AR_$name", host.resolve("bin/llvm-ar" + if (exe.isEmpty()) "" else ".exe"))
        // Android 15 phones may use 16 KB memory pages.
        environment("CARGO_TARGET_${name.uppercase()}_RUSTFLAGS", "-Clink-arg=-Wl,-z,max-page-size=16384")
        commandLine("cargo", "build", "--release", "--lib", "-p", "music-player", "--target", target)
    }
    val copy = tasks.register<Copy>("copy-$abi") {
        dependsOn(build)
        from(repo.resolve("target/$target/release/libmusicplayer.so"))
        into("src/main/jniLibs/$abi")
    }
    tasks.named("preBuild") { dependsOn(copy) }
}
