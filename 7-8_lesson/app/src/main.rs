fn main() {
    /*
    loop бесконечный цикл
    while пока условие
    for от и до
    match как switch
     */
    let a: u8 = 18 % 4; // остаток от деления на 4
    let a1: u8 = 20 % 4;
    println!("{} , {}", a, a1);


    let mut num0: u16 = 0;
    loop {
        if num0 > 100 {
            break;
        }
        println!("endloser Zyklus bis break {}", num0);
        num0 += 1;
    }
    

    let mut num: u8 = 1;
    while num <= 5 {
        println!("num < 6 und ist {}", num);
        num += 1;
    }

    for i in 0..101 {
        if i % 2 == 0 {
            println!("Alle gerade zahlen bis 100 , {}", i);
        };
    };

    match num {
        10 => println!("Num is 10"),
        0..=9 => {
            println!("Num ist zwischen 0 bis 9");
        },
        _ => println!("Num ist unbekant !")
    };

    let dein_alt_ist_genug: bool = true;

    let mut eintrit: String = String::new(); // создание пустой строки

    match dein_alt_ist_genug {
        true => eintrit = String::from("Komme rein !"),
        false => eintrit = String::from("Es ist zu früh")
    };

    println!("Eintritt {}", eintrit)
}

