fn main() {
    println!("Days: {}", 31);
    println!("Days: {}", 32);

    println!("{0}, this is {1}. {1}, this is {0}", "Bob", "Alice"); //positional arguments.

    println!(
        "{animal} | {fruit} | {vegetable}",
        animal = "Lion",
        fruit = "mango",
        vegetable = "tomato"
    );

    // Different types of stuff
    println!("Base10: {}", 787687);
    println!("Base2: {:b}", 787687);
    println!("Base8: {:o}", 787687);
    println!("Base16: {:x}", 787687);

    // justifying(padding)
    println!("{number}", number = 1);
    println!("{number:>7}", number = 1);
    println!("{number:<7}", number = 1);
    println!("{number:0>7}", number = 1);
    println!("{number:0<7}", number = 1);

    println!("{0} this {1}. {1} is {2}.{3} is {2}.", "H", "B", "O", "M");

    #[allow(dead_code)]
    struct Structure(i32); //lib not being used - Compiler silenced.

    let number: f64 = 1.0;
    let width: usize = 5;
    println!("{number:>width$}");
}
