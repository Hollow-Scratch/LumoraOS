fn main() {
    println!("cargo:rerun-if-changed=external/flanterm/src");

    cc::Build::new()
        .target("x86_64-unknown-none")
        .compiler("clang")
        .file("external/flanterm/src/flanterm.c")
        .file("external/flanterm/src/flanterm_backends/fb.c")
        .include("external/flanterm/src")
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
