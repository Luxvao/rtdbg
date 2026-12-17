fn main() {
    println!("cargo:rerun-if-env-changed=RTDBG_TRUST_RUNTIME");

    if std::env::var_os("RTDBG_TRUST_RUNTIME").is_none()
        && std::env::var_os("CARGO_FEATURE_INCLUDE_RUNTIME").is_some()
    {
        panic!(
            "Building without Just is unsupported. Bundled runtime may be stale. \
             Set RTDBG_TRUST_RUNTIME=1 to override."
        );
    }
}
