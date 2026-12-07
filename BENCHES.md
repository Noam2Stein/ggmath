# `ggmath` benchmarks

The [bench directory](bench) contains benchmarks.

These are microbenchmarks so take with a grain of salt.

There are a ton of operation benchmarks, so you almost always need to use `grep`.
There are workload benchmarks. There are benchmarks for `f32` and `f64` types.

Operation benchmarks use the naming `{library}_{object-kind}{a/u}_{element-type}_{operation}`, for example
`ggmath_mat4a_f32_transpose`. Naming for other libraries uses type and function names of ggmath, not the
other libraries, for example `glam` benchmarks use the naming `rotor3a` for its `Quat` type.

These benchmarks aim to compare the performance of:

- `ggmath` vs other libraries, currently only `glam`
- Aligned vs unaigned types
- AoS vs SoA types
- Operations vs other operations
- Same operation on different mathematical objects e.g. matrix3 vs rotor3

To upload benchmark results, use:

```bash
cargo bench --features wide --bench main > BENCH_RESULTS
```

And add the appropriate suffix.
