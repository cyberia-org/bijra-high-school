# Bijra High School (`cyberia-org/bijra-high-school`)

Pure Rust + WebAssembly (`wasm-bindgen`) responsive landing page for **Bijra High School** (`H8JW+GX4, Bijra Mahali Para Rd, near IQ City Hospital, Bijra, Durgapur, West Bengal 713205`).

- **Live Site**: https://cyberia-org.github.io/bijra-high-school/
- **COCOMO II.2000 Web Report**: https://cyberia-org.github.io/bijra-high-school/cocomo.html
- **COCOMO II.2000 Markdown Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)
- **Google Maps**: https://maps.app.goo.gl/tuYrSRyHYoajpRE79

## Verify Locally

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
