fn main() {
    println!("cargo:rerun-if-changed=vendor/flanterm/src");

    cc::Build::new()
        .target("x86_64-unknown-none") // Overrides the single-component "x86_64" filename
        .compiler("clang")             // Uses clang directly for cross-compilation
        .file("vendor/flanterm/src/flanterm.c")
        .file("vendor/flanterm/src/flanterm_backends/fb.c")
        .include("vendor/flanterm/src")
        .flag("-std=c11")
        .flag("-ffreestanding")
        .flag("-fno-stack-protector")
        .flag("-fno-pic")
        .flag("-mcmodel=kernel")
        .flag("-mno-red-zone")
        .flag("-mno-mmx")
        .flag("-mno-sse")
        .flag("-mno-sse2")
        .flag("-msoft-float")
        .compile("flanterm");
}
