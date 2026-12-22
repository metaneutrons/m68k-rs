# Rumiga's m68k interpreter

This fork builds a portable interpreter based on Ben Letchford's
[m68k-rs 0.19.0](https://github.com/benletchford/m68k-rs/tree/ff2b67496f2b58185633ce32e6f45386f2519edc)
under the [MIT licence](LICENSE). The fork tracks upstream `master`.
The portable profile is unpublished. It compiles a subset of the upstream
API and leaves the batch and JIT sources outside the build.

## Local integration

- CPU accesses go through `AddressBus`. The interpreter retains prefetch,
  bus ordering, model-specific timing and exception handling. The JIT,
  translated memory windows, optimized batch executor and trace caches
  are omitted. Safe indexing keeps `unsafe_code = "forbid"` in force.
- `std` enables the host runtime. The desktop also enables `fpu` for
  floating-point instructions. The stock `no_std` build uses `core` and
  `alloc`, retains the register representation and routes unsupported
  F-line instructions to the guest exception path. The crate has no
  external dependencies. Both profiles use the upstream MSRV.
- `step` and `step_with_hle_handler` consume the bus IPL sample when an
  instruction retires. Entry clocks are included. An interrupt that wakes
  STOP enters the handler without executing its first opcode.

- `CpuCore` is cloneable at instruction boundaries. Its persistent latches,
  translation entries and timing state are available to the
  [desktop codec](https://github.com/metaneutrons/rumiga/blob/main/desktop/src/state/v1/cpu.rs). File formats and
  serialization dependencies belong to the host.

## Verification

Run the following checks on the integration branch. Run the full upstream
suite on each proposed change before adding the portable profile.

```sh
cargo test --locked
cargo test --locked --no-default-features --features no_std
cargo build --locked --release --no-default-features --features no_std --target riscv32imafc-unknown-none-elf
```
