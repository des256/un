# The Compute Story

## Crates

- `gpu`: Vulkan-style API, backends for Vulkan and WebGPU
- `compute`: IR, weights store, planner, bake, CPU reference, backend traits
- `compute_macros`: the macros that need a separate crate
- `compute_gpu`: compute's backend traits on top of `gpu`, and shader code generator
- `cuda`, `tensorrt`, `hailo`, `rknn`: backend crates
- `image`: image manipulation library
- `nn`: deep learning library
- `sim`: simulation library
- `render`: rudimentary engine
- `win`: window system integration

## Macros

`#[kernel]`:
`#[region(...)]`:
`#[derive(Element)]`:
`#[derive(Bindings)]`:
