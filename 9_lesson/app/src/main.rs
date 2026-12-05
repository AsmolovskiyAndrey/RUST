use std::io; // io - input/output, std - стандартная библеотека

// fn main() {
//     println!("Geben Sie Ihre Name ein");

//     let mut name: String = String::new();

//     match io::stdin().read_line(&mut name) {
//         Ok(_) => {
//             println!("Hallo {}", name)
//         },
//         Err(e) => {
//             println!("Error {}", e)
//         }
//     }
// }
fn main() {
    let mut a_str = String::new();
    let mut b_str = String::new();
    let mut c_str = String::new();

    println!("Lösen quadratische Gleichung !");
    println!("Gib Zahl a ein : ");

    match io::stdin().read_line(&mut a_str) {
        Ok(_) => {},
        Err(e) => {println!("Fehler in eingeben {}", e)}
    };
    println!("Gib Zahl b ein : ");

    match io::stdin().read_line(&mut b_str) {
        Ok(_) => {},
        Err(e) => {println!("Fehler in eingeben {}", e)}
    };
    println!("Gib Zahl c ein : ");

    match io::stdin().read_line(&mut c_str) {
        Ok(_) => {}
        Err(e) => {println!("Fehler in eingeben {}", e)}
    };

    let a: f64 = a_str.trim().parse().unwrap(); //преобразуем строку в число
    let b: f64 = b_str.trim().parse().unwrap();
    let c: f64 = c_str.trim().parse().unwrap();

    let diskiminant: f64 = b*b - 4.0 * a * c;

    if diskiminant > 0.0 {
        let x1 = ((-b) + diskiminant.sqrt()) / (2.0 * a);
        let x2 = ((-b) - diskiminant.sqrt()) / (2.0 * a);
        println!("Gibt es 2 Lösungen, Discriminant = {}, x1 = {}, x2 = {}", diskiminant, x1, x2);
    }
    if diskiminant == 0.0 {
        let x = (-b) / (2.0 * a);
        println!("Gibt es 1 Lösung, Discriminant = 0, x = {}", x);
    }
    else {
        println!("Gibt es keine Lösungen, Discriminant < 0");
    }
}