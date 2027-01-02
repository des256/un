# The "smallest value of 0" condition of `Buffer::conv()` looks unreachable

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute::Buffer::conv.3], [compute::Buffer::conv.4], [compute::Dim::bounds.2]
- Rust items: `Buffer::conv`, `Dim::bounds`
- Tests: `crates/compute/tests/graph_ops.rs`

## Root cause

Contradictory in effect: [compute::Buffer::conv.3] names two failures of the result dimension, `Dim::bounds()` is `None` or its smallest value is 0. With the formula of [compute::Buffer::conv.4], `(n + 2 * p - k) / s + 1`, the smallest value is at least 1 whenever the subtraction cannot go below zero, and when it can, [compute::Dim::bounds.2] makes the result `None`. The second condition can therefore not occur by itself.

## Evidence

0007 T14 (test): "The sub-condition 'Dim::bounds() has a smallest value of 0' appears unreachable for the formula (n + 2p - k) / s + 1: whenever n_min + 2*p_min < k the intermediate subtraction underflows and bounds() returns None instead of Some((0, ...)); when n_min + 2*p_min >= k the minimum result is always >= 1. Only the None case is covered by the test." The condition is implemented and untested.

## Options

1. **Drop the condition (recommended).** Reduce [compute::Buffer::conv.3] to "... or when `Dim::bounds()` of a dimension of the result is `None`". Nothing observable changes. Cost: if the formula later gets dilation or another padding mode, the condition has to be reconsidered.
2. **Say what it guards.** If the intent is that an input dimension of 0 or a weight dimension of 0 is an error, state that directly ("when a dimension of `self` or of `weights` can be 0"); that is reachable and testable, and is a new requirement.
3. **Keep it** as a defensive condition and mark it as not testable. The next tester will report it again.
