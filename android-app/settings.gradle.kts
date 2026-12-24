pluginManagement {
    repositories { google { content { includeGroupByRegex("com\\.android.*"); includeGroupByRegex("com\\.google.*"); includeGroupByRegex("androidx.*") } }; mavenCentral(); gradlePluginPortal() }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories { google { content { includeGroupByRegex("com\\.android.*"); includeGroupByRegex("com\\.google.*"); includeGroupByRegex("androidx.*") } }; mavenCentral() }
}
rootProject.name = "sms-bridge"
include(":core")
// Android SDK ছাড়া শুধু core-এর টেস্ট চালাতে: ./gradlew :core:test -PcoreOnly
if (!providers.gradleProperty("coreOnly").isPresent) include(":app")
