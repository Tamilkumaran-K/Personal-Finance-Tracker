# Contributing to My Finance

Anyone can [open an issue](https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/issues) or send a pull request. Use made-up transactions in examples. Keep personal records, reports, PINs, backups and screenshots with real balances out of public issues and commits.

## Build on Windows x64

Install stable Rust with the MSVC toolchain and Visual Studio Build Tools with the Desktop development with C++ workload. Fork the repository, clone your fork and create a branch. In PowerShell, run

```powershell
cargo fmt --check
cargo test --locked
cargo build --release --locked
```

The result is `target\release\my-finance.exe`. Launching it installs the app for the current Windows user and uses that user's real finance data. Use a separate Windows profile for manual tests. Automated tests use temporary files.

Include a short description of your change and how you tested it in your pull request. Keep saved files readable across releases. Add migration tests with synthetic data when you change the file format. Contributions to the code are under the MIT license.

## Publish a stable version

Only maintainers with push access publish releases. An ordinary push to main runs tests. To release, bump the package version in Cargo.toml, run `cargo check` to refresh Cargo.lock, and include both files in the reviewed change. After merging and updating your local main branch, run

```powershell
cargo test --locked
$metadata = cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json
$tag = "v" + $metadata.packages[0].version
git tag $tag
git push origin $tag
```

Use a fresh, increasing `vMAJOR.MINOR.PATCH` tag. The [Windows workflow](.github/workflows/windows.yml) checks the version, tests and builds on Windows x64, then uploads `My-Finance.exe`, its checksum and licenses to GitHub Releases. Keep this asset name stable. Do not move released tags or replace binaries in place.

After publishing, run `cargo test --locked verify_live_release -- --ignored --nocapture` to download and verify the public executable without launching it. Check the prompt and restart using a previous update-enabled release in a test Windows profile.
