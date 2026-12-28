fn main() {
    // Shadowing
    // let x = 5;
    // let x = x + 1;
    //
    // {
    //     let x = x * 2;
    //     println!("The value of x in the inner scope is : {x}");
    // }
    //
    // println!("The value of x is: {x}");

    // Floating point types
    // let x = 2.0; // f64
    //
    // let y: f32 = 3.0; // f32

    let tup = (500, 5.4, 1);

    let (x, y, z) = tup;

    println!("The value of y is : {y}");

    let xx: (i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = xx.0;
    let six_point_four = xx.1;
    let one = xx.2;

    println!(
        "The value of five_hundred is {five_hundred}, value of six_point_four is {six_point_four}, value of one is {one}"
    );

    let mut yy: (i32, i32) = (1, 2);

    // Arrays
    let a: [i32; 5] = [1, 2, 3, 4, 5];

    let aa = [3; 5]; // this is an array of size 5 with all values 3

    let first = a[0];
    let second = a[1];
    println!("the value of first is {first}, value of second is {second}");
}
