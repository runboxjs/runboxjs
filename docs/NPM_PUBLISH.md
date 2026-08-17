# RunboxJS npm Publish Guide

This project publishes the JavaScript package as `@runboxjs/runboxjs` from `runbox/pkg`.
The recommended flow is the scripted build/publish pipeline in `publisher/build.mjs`.

## Prerequisites

- npm account with publish permissions for the `@runboxjs` org/scope
- `npm login` completed locally
- Account with 2FA enabled, or a **granular access token** with "Bypass 2FA for automation" (required by npm for publish)
- Rust + `wasm-pack` installed
- clean working tree recommended

## Version Sources

- Rust crate version: `Cargo.toml`
- npm package template: `publisher/pkg-template.json`
- generated publish manifest: `pkg/package.json`

`publisher/build.mjs` synchronizes versions and writes `pkg/package.json` from `publisher/pkg-template.json`.

## Recommended Publish Flow

### 1. Build (no bump)

```bash
node publisher/build.mjs
```

This will:

1. read versions from Cargo and existing `pkg/package.json`
2. choose highest valid semver as base
3. run `wasm-pack build --target web --release`
4. regenerate `pkg/package.json` from template (`name: @runboxjs/runboxjs`)

### 2. Bump version (optional)

```bash
node publisher/build.mjs --bump patch
# or --bump minor / --bump major
```

### 3. Publish

```bash
node publisher/build.mjs --publish
```

Or combine bump + publish in two explicit steps:

```bash
node publisher/build.mjs --bump patch
node publisher/build.mjs --publish
```

Scoped packages are published with `--access public` (already set in `publishConfig` and the build script).

## Manual Verification Checklist

Before publishing, verify:

- `pkg/package.json` has `name: @runboxjs/runboxjs`
- version is the expected one
- `pkg/runbox.js` exists
- `pkg/runbox_bg.wasm` exists
- `pkg/runbox.d.ts` exists

You can inspect package contents with:

```bash
cd pkg
npm pack --dry-run
```

## Common Release Issues

### Version goes backwards

Run the scripted flow from repo root (`node publisher/build.mjs`) so it compares Cargo/package versions and uses the highest semver baseline.

### wasm-pack failure: crate-type must be cdylib

Ensure `Cargo.toml` contains:

```toml
[lib]
crate-type = ["cdylib", "rlib"]
```

### Wrong package name in generated pkg/package.json

`publisher/pkg-template.json` is source of truth. Keep `name` as `@runboxjs/runboxjs`.

### npm auth / 2FA errors

```text
403 Two-factor authentication or granular access token with bypass 2fa enabled is required
```

Create a granular access token at https://www.npmjs.com/settings/~/tokens with publish permission and "Bypass two-factor authentication", then:

```bash
npm logout
npm login
# or: npm config set //registry.npmjs.org/:_authToken <TOKEN>
npm whoami
```

### Scope / org missing

First publish of `@runboxjs/runboxjs` requires access to the `@runboxjs` organization on npm. Create it at https://www.npmjs.com/org/create if needed, then add your user.

## Post-Publish Checks

```bash
npm view @runboxjs/runboxjs version
npm view @runboxjs/runboxjs versions --json
```

Then test install in a clean sample app.
