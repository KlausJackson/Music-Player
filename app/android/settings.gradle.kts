pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "Music Player"
include(":app", ":slimui")
project(":slimui").projectDir = file("../../../slimui/android")
