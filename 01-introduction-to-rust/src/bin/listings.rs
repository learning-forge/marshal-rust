fn main() {
    println!("{}", factorial(15));
    display_firstname(("Stark", "Tony"))
}

fn factorial(n: i64) -> i64 {
    // Code Listing 1.1. Factorial is a pure function and expression; adapted for 64-bit integers from 32-bit in the text.
    match n {
        0..=1 => 1,
        _ => n * factorial(n - 1),
    }
}

fn display_firstname(name: (&str, &str)) {
    // Code listing 1.2. The display_firstname function displays a first name
    // Book uses:
    // match name{
    //     (_, first) => println!("{}", first),
    // }
    // but `let` is also pattern matching, and is idiomatic for a single irrefutable arm.
    // adapting the listing after Clippy warning: "this match could be written as a `let` statement"

    let (_, first) = name;
    println!("{}", first);
}
