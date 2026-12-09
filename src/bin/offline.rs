#[cfg(target_arch = "wasm32")]
fn main() {
  use aos::App;
  use leptos::mount::mount_to_body;

  console_error_panic_hook::set_once();
  mount_to_body(App);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}
