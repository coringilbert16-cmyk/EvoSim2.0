# Development workflow

## Rust formatting

Install the repository's formatting hook once per local clone:

```sh
sh scripts/install-git-hooks.sh
```

Before a commit containing staged Rust files, the hook runs `cargo fmt --all`
and stages formatting changes for those already-staged Rust files. This avoids
routine formatting-only CI failures. The hook requires the Rust toolchain.

You can also format manually at any time:

```sh
cargo fmt --all
```

CI independently runs `cargo fmt --all -- --check`. The CI check remains
strict: it verifies the committed tree and does not silently rewrite it.
