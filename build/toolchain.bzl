"""Expose the Rust distribution pinned by flake.lock to Bazel."""

_TOOLS = {
    "cargo": "PROJECT_CHECK_CARGO",
    "cargo-clippy": "PROJECT_CHECK_CLIPPY",
    "clippy-driver": "PROJECT_CHECK_CLIPPY",
    "rustc": "PROJECT_CHECK_RUST",
    "rustdoc": "PROJECT_CHECK_RUST",
    "rustfmt": "PROJECT_CHECK_RUSTFMT",
}

def _prefix(ctx, name):
    value = ctx.getenv(name)
    if not value:
        fail("%s is unset: run Bazel inside `nix develop`" % name)
    return value

def _nix_rust(ctx):
    for tool, variable in _TOOLS.items():
        ctx.symlink(_prefix(ctx, variable) + "/bin/" + tool, "bin/" + tool)
    ctx.symlink(_prefix(ctx, "PROJECT_CHECK_RUST") + "/lib", "lib")
    ctx.template("BUILD.bazel", ctx.attr.build_file, {
        "{native_path}": _prefix(ctx, "PROJECT_CHECK_NATIVE_PATH"),
    })
    ctx.file("environment.bzl", "TEST_PATH = %s\n" % repr(_prefix(ctx, "PROJECT_CHECK_TEST_PATH")))

nix_rust = repository_rule(
    implementation = _nix_rust,
    attrs = {"build_file": attr.label(mandatory = True)},
)
