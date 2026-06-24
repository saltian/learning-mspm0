# learning-mspm0

Learning MSPM0 embedded development with Rust.

## Hardware

- MCU: Texas Instruments MSPM0G3507 (ARM Cortex-M0+)
- Board: MSPM0G3507 LaunchPad (LP-MSPM0G3507)
- Debugger: On-board XDS110 (via probe-rs / cargo-flash)

## Toolchain

- Rust (nightly, target: `thumbv6m-none-eabi`)
- [probe-rs](https://probe.rs/) / cargo-flash for flashing

```bash
# Build
cargo build --release --target thumbv6m-none-eabi

# Flash
cargo flash --chip MSPM0G3507 --target thumbv6m-none-eabi --release
```

## Projects

| Directory | Description |
|-----------|-------------|
| [led_blink](./led_blink) | GPIO LED blink (active-low on GPIOB.9) |

## License

MIT
