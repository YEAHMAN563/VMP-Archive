mod vmprotect;
use std::io::{self, Write};

fn main() {
    vmprotect::function();

    print!("Input password: ");
    let _ = io::stdout().flush();

    let mut buf = String::new();
    if io::stdin().read_line(&mut buf).is_err() {
        return;
    }

    let num: i32 = buf.trim().parse().unwrap_or(0);

    if num % 17 == 13 {
        println!("Correct password");
    } else {
        println!("Incorrect password");
    }
}
