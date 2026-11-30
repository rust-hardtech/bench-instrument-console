# Bench Instrument Console

Bench Instrument Console displays measurements from a connected multimeter or
bench power supply. It plots readings as they arrive and exports recording
sessions to CSV, XLSX, or JSON. The desktop application uses Rust and egui.

## Device connections

| Instrument | Connection | Available operations |
| --- | --- | --- |
| OWON XDM1041, XDM1241, XDM1051, XDM1251, XDM2041, XDM3041, XDM3051 | USB serial, SCPI | Read measurements and change supported meter settings |
| Victor 86B/C/D | USB HID on older hardware or USB serial on newer hardware | Read the meter display |
| Victor 86E | USB serial | Read the meter display |
| Kiprim DC620S | USB serial, OWON SPE SCPI dialect | Monitor voltage, current, and power, and adjust setpoints and output |

Use the connection type that matches the interface presented by your device.
Other OWON SPE or Kiprim DC models may use the same commands. Confirm the model
and its responses before relying on compatibility.

## Build and launch

Install Rust 1.95.0 with rustup. On Debian or Ubuntu, install the native build
dependencies first:

```sh
sudo apt install build-essential pkg-config libudev-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libwayland-dev
cargo run --locked --bin bench-instrument-console
```

For an optimized binary, use
`cargo build --locked --release --bin bench-instrument-console`.
The GUI runs in a local graphical session. On Linux, the current user also
needs permission to open the instrument's serial or HID device. On Windows,
install the device's USB serial driver if no COM port appears.

## Check a measurement on the bench

1. Connect an OWON meter with a data-capable USB cable. Choose
   **SCPI Serial (OWON)**, select its port, and click **Connect**.
2. Apply a stable, known DC signal. Check that the reading and unit match the
   meter display and that the graph tracks a change in the input.
3. Start a recording, collect several samples, then stop and export a CSV.
   Check that the values and timestamps agree with the capture. In the recording
   window, choose **Unix milliseconds** for numeric timestamps on subsecond
   samples, **Unix seconds** for whole seconds, or **RFC3339** for readable
   date and time.

For a Victor meter, select the matching **Victor Serial** or **Victor USB HID**
option and change ranges on the meter itself. For a Kiprim DC620S, leave the
output off for the first connection and confirm device identification and
displayed setpoints before an output check.

See the [OWON XDM1000 programming manual](https://files.owon.com.cn/software/Application/XDM1000_Digital_Multimeter_Programming_Manual.pdf)
and the [OWON downloads page](https://en.owon.com.cn/download.html) for
model-specific documentation.

## Profiles and local automation

Use **Menu → New window** to open a second session or launch the GUI with
`--profile NAME` after Cargo's `--` separator. Profiles store connection
settings and recording preferences per window. For instruments with SCPI
control, **Menu → SCPI macros** saves command sequences for later use.

The optional `bench-instrument-console-mcp` executable forwards MCP requests
over stdio to an open desktop window. Enable the loopback listener in
**Menu → Agent** and leave **Allow agent control** off for monitoring.
The default endpoint is `127.0.0.1:9741`. Set
`BENCH_INSTRUMENT_CONSOLE_AGENT` or pass `--endpoint host:port` to use a
different listener.

## Verify without hardware

```sh
cargo test --locked --all-targets
cargo run --locked --bin victor-86bcd-explore
```

The tests cover instrument response parsing and application logic. The Victor
capture utility decodes the bundled serial sample file without opening a port.
Use the bench procedure above to verify an actual connection and recording.

## License

The application is available under the [MIT License](LICENSE).
