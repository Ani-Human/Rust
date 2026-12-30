#[derive(Debug)]
struct Structure(i32);

#[derive(Debug)]
struct Person<'a> {
    name: &'a str,
    age: u8,
}

#[derive(Debug)]
struct Deep(Structure);

fn main() {
    println!("Number of planets in out solar system: {:?}", 8); //same results with {}, {:}, {?}

    println!(
        "{0:?} {1:} was a great {profession}", //giving the position argument isn't necessary. Differences to be noted!
        "Warren",
        "Buffet",
        profession = "Investor"
    );

    // `Structure is printable`
    println!("Now the {:?} will print!", Structure(3)); //to print `Structure`, `{:?}` format is required.

    println!(
        "Deep Structure will get printed too: {:?}",
        Deep(Structure(5))
    );

    // Pretty print with Person struct
    let name = "Peter";
    let age = 28;
    let Peter = Person { name, age };

    println!("{:#?}", Peter); //Peter lil baby, Im feelin lonely XD
}
