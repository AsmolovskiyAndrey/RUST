
const MEIN_CONST: u8 = 42; // константы можно в отличии от let объявлять вне функции но с определением типа
fn main() {
    let array1 = [ 1 , 2 , 3 , 4 , 5 ]; // длинну массива поменять нельзя
    println!("{:?}", array1); // для вывода массива необходимо указать :?
    for i in array1.iter() {
        println!("{}", i);
    }

    let mut array2: [i8 ; 3] = [ 1 ,2 , 3 ];
    array2[0] = 5;
    println!("{}", array2[0]);

    let array3 = [3; 10]; // запишет в массив 10 троек
    println!("{:?}",array3);

    println!("{}", MEIN_CONST);
}
