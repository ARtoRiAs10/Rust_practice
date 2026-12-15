# Chapter 15: Smart Pointers — Rust Book practice

Learning material first, then code: read the book sections, note the concepts, run/poke each exercise file.

## Book sections
- [Box](https://doc.rust-lang.org/book/ch15-smart-pointers-ch15-01-box.html)
- [Deref](https://doc.rust-lang.org/book/ch15-smart-pointers-ch15-02-deref.html)
- [Drop](https://doc.rust-lang.org/book/ch15-smart-pointers-ch15-03-drop.html)
- [Rc](https://doc.rust-lang.org/book/ch15-smart-pointers-ch15-04-rc.html)
- [RefCell](https://doc.rust-lang.org/book/ch15-smart-pointers-ch15-05-interior-mutability.html)
- [Reference cycles](https://doc.rust-lang.org/book/ch15-smart-pointers-ch15-06-reference-cycles.html)
- [RefCell vs Rc](https://doc.rust-lang.org/book/ch15-smart-pointers-ch15-07-smart-pointers.html)

## Key concepts
- `Box<T>` = heap indirection (recursive types, large values); `Deref` makes it feel like a reference.
- `Drop` trait: RAII cleanup; early `drop(x)`.
- `Rc<T>` shared ownership (single thread); `RefCell<T>` interior mutability (checked at runtime).
- `Rc<RefCell<..>>` = shared + mutable; cycles leak (use Weak to break them).

## Exercises (this topic's code)
- `smart_pointers.rs` — run: `rustc --edition 2021 practice/ch15-smart-pointers/smart_pointers.rs -o /tmp/p && /tmp/p`

- `refcell_messenger.rs` — run: `rustc --edition 2021 practice/ch15-smart-pointers/refcell_messenger.rs -o /tmp/p && /tmp/p`

- `deref_coercion.rs` — run: `rustc --edition 2021 practice/ch15-smart-pointers/deref_coercion.rs -o /tmp/p && /tmp/p`

## Pitfalls to notice while running
- Deref coercion: `&Box<String>` works where `&str` expected.
- Interior mutability trades compile-time checks for runtime `BorrowMutError` panics — use deliberately.
