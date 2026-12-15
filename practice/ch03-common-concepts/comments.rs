// Book 3.4: comments. Line comments like this one.
// Block comments nest: /* outer /* inner */ still comment */
/// Doc comment: documents the item below (shows in `cargo doc`).
fn documented() -> &'static str { "doc comments attach to items" }
fn main() {
    println!("{}", documented());
    // TODO-style comments are just convention; rustc has no lint for keeping them fresh.
}
