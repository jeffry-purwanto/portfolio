# My First Application Using the Rust Dioxus Framework

This is my first web application built with **Rust** and the **[Dioxus](https://dioxuslabs.com/)** framework, compiled to **WebAssembly (WASM)** and deployed as a personal portfolio site for **Jeffry Purwanto** (SAP ABAP Developer).

## Overview

Built to explore modern Rust-based frontend development, this project uses Dioxus RSX components to render a responsive single-page portfolio site without writing a separate JavaScript framework frontend.

### Highlights
- **Interactive Flippable ID Card (`IdCard`)**: Click or press `Enter` / `Space` to flip between the front profile badge and a back view featuring a `hello.abap` code snippet.
- **Structured Portfolio Sections**:
  - **Hero & Quick Stats**: Introduction, call-to-action links, and career highlights.
  - **About**: Background across Mining, Manufacturing, Retail, and Logistics, plus a visual overview of the BI modernization pipeline (`SAP HANA -> n8n -> PostgreSQL -> Superset`).
  - **Skills & SAP Modules**: Categorized skill cards (`ABAP core`, `UI & OData`, `Data & BI`, `Integration`) and 11 SAP modules (`SD`, `MM`, `FI`, `CO`, `PP`, `PM`, `FM`, `WM`, `PS`, `QM`, `HR`).
  - **Experience Timeline**: Career history from software engineering internship to current SAP ABAP & BI modernization work.
  - **Education & Certifications**: Academic background and SAP / BI certifications.
  - **Contact**: Direct links for Email, LinkedIn, and WhatsApp.
- **UI Enhancements**: Scroll reveal, section background transitions, active navigation spy, and card tilt effects powered by `assets/effects.js` and styled with `assets/main.css`.

## Tech Stack

- **Language**: Rust (Edition 2024)
- **Framework**: Dioxus `0.7.10` (`web` feature)
- **Target**: `wasm32-unknown-unknown`
- **Deployment**: GitHub Actions + GitHub Pages

## Project Structure

```text
.
├── .github/workflows/deploy.yml   # CI/CD workflow for GitHub Pages
├── assets/
│   ├── effects.js                 # Scroll reveal, section tones, nav spy, card tilt
│   ├── jeffry.jpg                 # Profile photo
│   └── main.css                   # Stylesheet
├── src/
│   └── main.rs                    # Dioxus application and RSX components
├── Cargo.toml                     # Rust package and dependency manifest
└── Dioxus.toml                    # Dioxus web app configuration (title & base_path)
```

## Running Locally

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) toolchain with the WASM target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started) (`0.7.10`):
  ```bash
  cargo install dioxus-cli --version 0.7.10 --locked
  # or: cargo binstall dioxus-cli@0.7.10
  ```

### Start the Development Server
```bash
dx serve
```
Then open `http://localhost:8080` in your browser.

### Build for Production
```bash
dx bundle --web --release
```

## Deployment (GitHub Pages)

This repository includes `.github/workflows/deploy.yml`, which automatically builds and deploys the WASM bundle on every push to `main`:

1. Set `base_path` in `Dioxus.toml` to match your repository name (currently `"portfolio"`, or remove it if deploying to `<username>.github.io`).
2. In your GitHub repository, go to **Settings → Pages → Build and deployment → Source** and select **GitHub Actions**.
3. Push to `main` to trigger the deployment workflow. The live site will be available at `https://jeffry-purwanto.github.io/portfolio/`.
