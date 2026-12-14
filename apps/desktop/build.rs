fn main() {
    println!("cargo:rerun-if-changed=windows/app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // GPUI loads icon resource 1 for its windows; this puts the app icon there.
        embed_resource::compile("windows/app.rc", embed_resource::NONE).manifest_optional().unwrap();
    }
}
