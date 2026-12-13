fn main() {
    println!("cargo:rerun-if-changed=cpp/initplan.cpp");
    println!("cargo:rerun-if-changed=cpp/initplan.h");

    // The C++ side is plain C-style code on purpose: no STL, no exceptions, no RTTI, so the
    // static archive links into the Rust cdylib against bionic without pulling libc++ in.
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .warnings(false)
        .flag_if_supported("-fno-exceptions")
        .flag_if_supported("-fno-rtti")
        .cpp_link_stdlib(None::<&str>)
        .file("cpp/initplan.cpp")
        .compile("aemu_initplan");
}
