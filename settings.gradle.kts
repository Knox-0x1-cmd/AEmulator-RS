pluginManagement {
    repositories {
        // Google's mirror of Maven Central. The runner IP is regularly throttled by
        // repo.maven.apache.org (HTTP 429), which used to fail the whole build.
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        google()
        mavenCentral()
    }
}
rootProject.name = "AEmulator"
include(":app")
