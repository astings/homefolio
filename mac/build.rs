fn main() {
    #[cfg(feature = "updates")]
    {
        let frameworks = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/sparkle");
        assert!(
            frameworks.join("Sparkle.framework/Sparkle").is_file(),
            "Run ./mac/sparkle.sh before building with updates"
        );
        println!("cargo:rerun-if-changed=updates.m");
        println!("cargo:rerun-if-changed=../target/sparkle/Sparkle.framework/Headers");
        cc::Build::new()
            .file("updates.m")
            .flag("-fobjc-arc")
            .flag(format!("-F{}", frameworks.display()))
            .compile("homefolio_updates");
        println!("cargo:rustc-link-search=framework={}", frameworks.display());
        println!("cargo:rustc-link-lib=framework=Sparkle");
        println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Frameworks");
    }
}
