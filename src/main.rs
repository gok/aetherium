fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke-test") {
        if let Err(e) = aetherium::run_smoke_test() {
            eprintln!("METAL_SMOKE_FAILED: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--bench") {
        if let Err(e) = aetherium::run_bench() {
            eprintln!("METAL_BENCH_FAILED: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--validate-realms") {
        if let Err(e) = aetherium::run_validate_realms() {
            eprintln!("REALM_VALIDATION_FAILED: {e}");
            std::process::exit(1);
        }
        return;
    }
    aetherium::run_native();
}
