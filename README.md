# Boyang Qin · Developer Portfolio

A portfolio built with Rust and Dioxus, featuring projects across Rust, Kotlin, and Java.

## Run locally

Install the Dioxus CLI and start the web app:

```sh
cargo install dioxus-cli --version 0.7.10 --locked
dx serve --platform web
```

## Deploy

Pushing to `main` builds the WebAssembly app and deploys it to GitHub Pages through [GitHub Actions](.github/workflows/deploy.yml). To enable deployment, set **Settings → Pages → Build and deployment → Source** to **GitHub Actions**.

This repository is published at <https://qin-boyang.github.io/portfolio/>. The Dioxus `base_path` in `Dioxus.toml` is set to `portfolio` for the GitHub Pages project URL.

## Contact

Boyang Qin · Phoenix, Arizona · [LinkedIn](https://www.linkedin.com/in/qin-boyang) · [keaven07@hotmail.com](mailto:keaven07@hotmail.com)
