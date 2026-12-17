fn main() {
 if std::env::var_os("CARGO_FEATURE_VLC").is_some() {
  println!("cargo:rustc-link-arg=bridge.o");
  println!("cargo:rustc-link-arg=vlccore.lib");
  println!("cargo:rustc-link-arg=/EXPORT:vlc_entry__3_0_0f");
  println!("cargo:rerun-if-changed=bridge.o");
  println!("cargo:rerun-if-changed=vlccore.lib");
 }
}
