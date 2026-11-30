fn main() {
    if let Err(err) = bench_instrument_console::mcp_stdio::run() {
        eprintln!("bench-instrument-console-mcp: {err}");
        std::process::exit(1);
    }
}
