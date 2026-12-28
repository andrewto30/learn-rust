fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The reuslt is {result}");

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);
        index += 1;
    }

    for element in a {
        println!("the for loop value is: {element}");
    }

    for number in (1..4).rev() {
        println!("{number}!");
    }

    let todays_temp = farenheit_to_celsius(34.0);
    println!("Today's temp is {todays_temp}");
}

fn farenheit_to_celsius(f: f64) -> f64 {
    let result = (f - 32.0) * 5.0 / 9.0;

    result + 1.0
}
