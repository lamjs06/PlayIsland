//! What Windows shows about PlayIslandCore.exe: its name, who made it, its version and its icon. A program without these looks suspicious to virus scanners
fn main() {
    println!("cargo:rerun-if-changed=build.rs"); println!("cargo:rerun-if-changed=../installer/obj/icon.ico");
    // the "N" editions of Windows come without these two. Loaded at the first use, so the island starts there too; util::has_media asks before
    for a in ["/DELAYLOAD:mfplat.dll", "/DELAYLOAD:mfsensorgroup.dll", "delayimp.lib"] { println!("cargo:rustc-link-arg={a}"); }
    let mut r = winresource::WindowsResource::new();
    for (k, v) in [("ProductName", "PlayIsland"), ("FileDescription", "PlayIsland"), ("CompanyName", "lamjs06 (PlayIsland)"), ("LegalCopyright", "Copyright (c) 2026 lamjs06. MIT License"), ("InternalName", "PlayIslandCore"), ("OriginalFilename", "PlayIslandCore.exe"), ("Comments", "https://github.com/lamjs06/PlayIsland")] { r.set(k, v); }
    // installer/build.ps1 draws it first; a plain cargo build goes without
    if std::path::Path::new("../installer/obj/icon.ico").exists() { r.set_icon("../installer/obj/icon.ico"); }
    r.compile().expect("the version information");
}
