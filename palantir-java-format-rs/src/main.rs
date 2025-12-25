use palantir_java_format::Main;

fn main() {
    let mut main = Main::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match main.format(args) {
        Ok(code) => std::process::exit(code),
        Err(err) => {
            eprintln!("{}", err.message());
            std::process::exit(1);
        }
    }
}
