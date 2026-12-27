#[path = "../tools/dependency_guard.rs"]
mod guard;
#[test]
fn no_screen_capture_dependency() {
    guard::check(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
}
