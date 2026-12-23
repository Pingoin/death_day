build-android:
    flutter build appbundle

deploy-android: build-android
    cd android && fastlane deploy

# Dioxus port
serve:
    dx serve --platform desktop

test:
    cargo test

bundle-linux:
    dx build --platform desktop --release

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
