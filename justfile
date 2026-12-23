set dotenv-load := true

project_name := "death_day"
min_sdk := "30"
target_sdk := "36"
compile_sdk := "36"
keystore := "~/upload-keystore.jks"
key_alias := "upload"

# Date-based, so it rises with every build. Two builds in the same hour share a code.
version_code := `date +%Y%m%d%H`
version_name := `sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1`

android_dir := "target/dx/" + project_name + "/release/android/app"
android_res := android_dir + "/app/src/main/res"
gradle_path := android_dir + "/app/build.gradle.kts"
bundle_path := android_dir + "/app/build/outputs/bundle/release/app-release.aab"
bundle_out := "build/" + project_name + "-" + version_name + "-" + version_code + ".aab"

# --- Development ---

serve:
    dx serve --platform desktop

test:
    cargo test

# Rebuild assets/tailwind.css without a full build, using the Tailwind CLI dx downloads.
css:
    #!/usr/bin/env bash
    set -euo pipefail
    tailwind=$(ls -d "$HOME"/.local/share/.dx/tools/tailwindcss-*/tailwindcss 2>/dev/null | sort -V | tail -1 || true)
    if [ -z "$tailwind" ]; then
        echo "Tailwind CLI not found. Run 'just serve' once so dx downloads it." >&2
        exit 1
    fi
    "$tailwind" -i ./tailwind.css -o ./assets/tailwind.css

# Add a SQL migration. Needs sqlx-cli.
db-create-migration name:
    sqlx migrate add {{name}}

# --- Linux ---

bundle-linux:
    DEATH_DAY_VERSION_CODE={{version_code}} dx build --platform desktop --release

# --- Android ---

build:
    DEATH_DAY_VERSION_CODE={{version_code}} dx build --android --target aarch64-linux-android --release
    DEATH_DAY_VERSION_CODE={{version_code}} dx build --android --target x86_64-linux-android --release

# Apply the settings dx's generated Android project doesn't take from Dioxus.toml.
patch: build
    sed -i 's/minSdk = [0-9]\+/minSdk = {{min_sdk}}/' {{gradle_path}}
    sed -i 's/compileSdk = [0-9]\+/compileSdk = {{compile_sdk}}/' {{gradle_path}}
    sed -i 's/targetSdk = [0-9]\+/targetSdk = {{target_sdk}}/' {{gradle_path}}
    sed -i 's/versionCode = [0-9]\+/versionCode = {{version_code}}/' {{gradle_path}}
    sed -i 's/versionName = ".*"/versionName = "{{version_name}}"/' {{gradle_path}}
    sed -i 's#<string name="app_name">.*</string>#<string name="app_name">Death Day</string>#' {{android_res}}/values/strings.xml

# Replace dx's default launcher icon.
icon: build
    rm -rf {{android_res}}/mipmap-*
    cp -r resources/android/mipmap-* {{android_res}}/

# Build the Android App Bundle in build/.
bundle: icon patch
    cd {{android_dir}} && ./gradlew --configuration-cache bundleRelease
    mkdir -p build
    cp {{bundle_path}} {{bundle_out}}

# Sign the bundle with the upload key, ready for the Play Console.
sign: bundle
    jarsigner -verbose -sigalg SHA256withRSA -digestalg SHA-256 -keystore {{keystore}} {{bundle_out}} {{key_alias}}

# Install a debug build on the connected device or emulator.
debug: icon patch
    cd {{android_dir}} && ./gradlew --configuration-cache installDebug

# Start the emulator named by ANDROID_EMULATOR in .env.
emulator:
    emulator -avd ${ANDROID_EMULATOR}

# --- Flutter (until it is removed) ---

build-android:
    flutter build appbundle
