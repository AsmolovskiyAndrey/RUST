fn main() {
    let mut age: i8 = 20;
    println!("My alter war {}", age);
    age = 42;
    println!("My alter ist {}", age);

    let num: f32 = 11.234;
    println!("Number is {}", num);

    let name1: &str = "Andrii";
    println!("Name is {}", name1);

    let name2 = String::from ("AndriiAsm");
    println!("Besser so {}", name2)
}
