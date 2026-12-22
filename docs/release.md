# Releases

GitHub Releases are the primary download. SourceForge has the same files, not another build.

The version lives in `package.json`, and `Cargo.toml` must match: packaging stops if they differ.

```bash
npm run check && npm test
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
./scripts/package-release.sh
./scripts/prepare-sourceforge-release.sh
```

This writes the ZIP and its checksum to `dist`, and the files for SourceForge to `dist/sourceforge/v2.0.0`. The name carries the architecture of the Mac that builds it. Packaging also stops if the binaries contain paths from the home folder.

Before publishing, open the packaged app and test a lock, an unlock, and the shortcut. A build that compiles does not prove that input is blocked.

```bash
git tag v2.0.0
git push origin main v2.0.0
cd dist
gh release create v2.0.0 Dont-Touch-vlv-2.0.0-macos-arm64-unsigned.zip* \
  --title "Dont Touch vlv 2.0.0" --notes-file ../.github/release-notes/v2.0.0.md
```

Upload the files of `dist/sourceforge/v2.0.0` to a folder with the same name in the SourceForge project, and mark the ZIP as the default download for macOS. Then download the ZIP from both sites and compare the checksum.

The app is ad-hoc signed. Do not claim a Developer ID signature or notarization.
