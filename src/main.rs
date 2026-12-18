use std::env;
use std::process::ExitCode;

mod abi;

fn usage() -> &'static str {
    "usage: abidec <types> <hex-data>\n\nExample:\n  abidec uint256,address 0x..."
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() != 2 {
        return Err(usage().to_string());
    }
    let types = abi::parse_types(&args[0])?;
    let values = abi::decode_static(&types, &args[1])?;
    for value in values {
        println!("{}", value);
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() == 1 && (args[0] == "-h" || args[0] == "--help") {
        println!("{}", usage());
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {}", message);
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_names_the_binary() {
        assert!(usage().contains("abidec"));
    }

    #[test]
    fn run_requires_two_arguments() {
        assert!(run(&[]).is_err());
        assert!(run(&["uint256".to_string()]).is_err());
    }
}
