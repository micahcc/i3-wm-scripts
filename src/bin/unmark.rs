#[allow(dead_code)]
#[path = "mark.rs"]
mod mark_impl;
fn main() {
    mark_impl::select("unmark", true)
}
