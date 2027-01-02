# `#[derive(Element)]` has to repeat `Layout::size()` because it is not `const`

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute_macros::Element.1], [compute_macros::Element.3], [compute::Layout::size.1], [compute::ScalarKind::size.1]
- Rust items: `Layout::size`, `ScalarKind::size`, `Element::LAYOUT`, `Layout::Struct`, `Field`

## Root cause

Interface. `Element::LAYOUT` is a constant, and the layout of a struct holds the offset of each field and the total size, which are sums of the sizes of the field layouts. `Layout::size()` and `ScalarKind::size()` are ordinary functions in the skeleton, so the generated constant cannot call them.

## Evidence

0008 T40 (impl, macros): "Layout::size() and ScalarKind::size() are not const fn, so offset and size computation for static Field/Layout items requires const fn helpers (__scalar_kind_size, __layout_size) generated inline in the derive output. These replicate the logic of the non-const methods. Any future change to Layout variants must be mirrored in the generated helper." Every derived struct now carries its own copy of the size rules of [compute::Layout::size.1].

## Options

1. **Make both `const fn` (recommended).** Change the two signatures in `genus/crates/compute/element.rs`. The macro then calls `<F as Element>::LAYOUT.size()` and the copies go away. Cost: a skeleton change, and the bodies must stay within what `const fn` allows (a `match` and a loop over a slice, which it does).
2. **Add `Element::SIZE`.** An associated constant next to `LAYOUT`. The macro sums constants. It duplicates information that `LAYOUT` already has and every hand-written `Element` must keep the two in agreement.
3. **Leave it.** Works today. The copies diverge silently when a layout variant is added, and a test of the macro would be the only thing to notice.
