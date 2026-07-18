use std::env;
use std::process;
use uuid4_core::{format, generate_v4, validate};

const USAGE: &str = "Usage: uuid4 [OPTIONS]\n\nOptions:\n  --count N        number of UUIDs to print (default 1, max 100000)\n  --csv            print index,uuid rows with a header\n  --upper          print uppercase hexadecimal\n  --validate UUID  check a version 4 UUID and exit\n  -h, --help       show this help";

#[derive(Debug)]
struct Options {
    count: usize,
    csv: bool,
    upper: bool,
    validate: Option<String>,
}

fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut options = Options {
        count: 1,
        csv: false,
        upper: false,
        validate: None,
    };
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Err(USAGE.to_string()),
            "--csv" => options.csv = true,
            "--upper" => options.upper = true,
            "--count" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --count".to_string())?;
                options.count = parse_count(&value)?;
            }
            "--validate" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --validate".to_string())?;
                options.validate = Some(value);
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    if options.validate.is_some() && (options.csv || options.upper || options.count != 1) {
        return Err("--validate cannot be combined with output options".to_string());
    }
    Ok(options)
}

fn parse_count(value: &str) -> Result<usize, String> {
    let count: usize = value
        .parse()
        .map_err(|_| format!("invalid count: {value}"))?;
    if count == 0 || count > 100_000 {
        return Err("count must be between 1 and 100000".to_string());
    }
    Ok(count)
}

fn run<I>(args: I) -> Result<i32, String>
where
    I: IntoIterator<Item = String>,
{
    let options = parse_args(args)?;
    if let Some(value) = options.validate {
        return match validate(&value) {
            Ok(_) => {
                println!("valid");
                Ok(0)
            }
            Err(error) => {
                eprintln!("invalid: {error}");
                Ok(1)
            }
        };
    }
    if options.csv {
        println!("index,uuid");
    }
    for index in 0..options.count {
        let value = format(&generate_v4(), options.upper);
        if options.csv {
            println!("{index},{value}");
        } else {
            println!("{value}");
        }
    }
    Ok(0)
}

fn main() {
    match run(env::args().skip(1)) {
        Ok(code) => process::exit(code),
        Err(message) => {
            if message == USAGE {
                println!("{USAGE}");
                process::exit(0);
            }
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            process::exit(2);
        }
    }
}
