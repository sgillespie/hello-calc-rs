use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
}

fn main() {
    let _ = Args::parse();

    let inputs = [
        "10 * -20",
        "10 / 5",
        "1 + 2",
        "1 - 2",
        "1 / 2",
        "1 + 2 * 3",
        "(1 + 2) * 3",
        "10 / 3",
        "-0.05",
    ];

    for input in inputs {
        let expr = hello_calc::run_calc(input);
        println!("Evaluate: `{input}' = `{:?}'", expr);
    }
}
