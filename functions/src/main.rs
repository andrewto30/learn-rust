fn main() {
    println!("Hello, world!");
    another_function();
    function_with_a_parameter(5);
    print_labeled_measurements(7, 'h');
    // Statements do not return a variable
    // let y = 6; // this is a statement it has no return
    // Expressions evaluate to a value
    // 5 + 6 = 11 evaluates to 11 which; this is an expression
    // expressions can be part of statements - calling a function is an expression
    let y = {
        let x = 3;
        x + 1 // this has no semicolon bc expressions will turn into statements with it
    };

    println!("The value of y is {y}");

    let x = five();

    println!("The value of x is {x}");

    let z = plus_one(5);
    println!("the value of z is {z}");
}

fn another_function() {
    println!("Another function!");
}

fn function_with_a_parameter(x: i32) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurements(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
