fn main(){
    println!("{}",factorial(15));
    display_firstname(("Stark", "Tony"))
}

fn factorial(n:i64) -> i64 {
    // Code Listing 1.1. Factorial is a pure function and expression
    match n {
        0..=1=>1,
        _=> n * factorial(n - 1)
    }
}



fn display_firstname(name: (&str, &str)){
    // Code listing 1.2. The display_firstname function displays a first name
    match name{
        (_, first) => println!("{}", first),

    }
}

