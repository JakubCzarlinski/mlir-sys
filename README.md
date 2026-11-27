# mlir-sys

[![GitHub Action](https://img.shields.io/github/actions/workflow/status/femtomc/mlir-sys/test.yaml?style=flat-square)](https://github.com/femtomc/mlir-sys/actions)
[![Crate](https://img.shields.io/crates/v/mlir-sys.svg?style=flat-square)](https://crates.io/crates/mlir-sys)
[![License](https://img.shields.io/github/license/femtomc/mlir-sys.svg?style=flat-square)](LICENSE)

Rust bindings to [the MLIR C API](https://mlir.llvm.org/docs/CAPI/).

## Versioning

Starting with LLVM 21, this crate follows a versioning scheme similar to `llvm-sys`. The crate version is the LLVM version multiplied by 10 with a patch version:

- `mlir-sys` 230.0.x is compatible with LLVM/MLIR 23.x.x
- Previous versions (0.x.x) used a different versioning scheme

## Install

```sh
cargo add mlir-sys
```

This crate searches an `llvm-config` command on build and uses it to determine build configurations related to LLVM and MLIR. You can also use a `MLIR_SYS_230_PREFIX` environment variable to specify a custom directory of LLVM installation.

The C API bindings are automatically generated at build time by discovering all MLIR C headers from the LLVM installation. This means the bindings will match whatever headers your LLVM build provides, even if it includes custom or out-of-tree dialects.

### Custom Link Manifests

Set `MLIR_SYS_LINK_MANIFEST` to a UTF-8 file containing the complete ordered
MLIR/LLVM library list and its system libraries. Each nonempty line is a Cargo
link-library argument: `static=NAME` or `dylib=NAME`. Names are logical linker
names, without a filename prefix or extension. For example, `static=MLIRIR`
selects `libMLIRIR.a` on Unix or `MLIRIR.lib` with MSVC.

The manifest replaces library discovery and `llvm-config --system-libs`.
SDK version and header/library directories still come from `llvm-config`.
The C++ standard library remains controlled separately by `CXXSTDLIB` and the
`static-cxx-stdlib` feature; omit it from the manifest.

Entry order and repetitions are preserved. Empty or malformed manifests and
missing static archives are errors. Blank lines and surrounding whitespace are
allowed. Comments, paths, linker options, and other link-library kinds are not
supported. This option cannot be combined with `MLIR_SYS_LINK_SHARED=1`.

Without the option, the existing static/shared SDK discovery is unchanged.
Cargo watches the manifest, selected static archives, and SDK configuration
environment variables for changes.

### Using MLIR From Main

To build against MLIR built from the main branch (or any non-release version), enable the `no-version-check` feature to skip the LLVM version validation:

```sh
cargo add mlir-sys --features no-version-check
```

## License

[MIT](LICENSE)
