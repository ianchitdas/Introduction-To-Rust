fn main() {
    let language = String::from("Rust");
    print_name(language);
    println!("Still using: {}", language);
}

fn print_name(name: String) {
    println!("Language: {}", name);
}
