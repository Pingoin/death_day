# Vendored daisyUI plugins

`dx` runs the standalone Tailwind binary, which can't load npm packages, so
`tailwind.css` loads these official daisyUI 5.8.3 release files instead. No Node is needed
to build the app.

To update them, download the new files from the
[daisyUI releases](https://github.com/saadeghi/daisyui/releases) into this folder.
They are pinned on purpose, so a new daisyUI release can't change the app's look
unnoticed. Run `just css` afterwards and check the result.
