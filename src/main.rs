use std::io;


//the calculator
fn main(){
    let mut input: String;
    let mut the_num1: i32;
    let mut the_num2: i32;
    
    loop{
        println!("Введи действие: ");
        input = String::new();
        io::stdin().read_line(&mut input).expect("Ошибка чтения");
        let action = input.trim();
        if action == "exit"{
            break;
        }
        println!("Введи первое число: ");
        let mut num1 = String::new();
        io::stdin().read_line(&mut num1).expect("Ошибка чтения");
        the_num1 = match num1.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Это не число!");
                continue;
            }
        };
        println!("Введи второе число");
        let mut num2 = String::new();
        io::stdin().read_line(&mut num2).expect("Ошибка чтения");
        the_num2 = match num2.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Это не число!");
                continue;
            }
        };

        match input.trim(){
            "+" => plus(the_num1, the_num2),
            "-" => minus(the_num1, the_num2),
            "*" => multiply(the_num1, the_num2),
            "/" => division(the_num1, the_num2),
            _ => println!("Ошибка в инпуте"),
        };
    }
    println!("Прощай");
}



fn plus(a: i32, b: i32){
    let res: i32 = a+b;
    println!("Результат: {}", res);
}

fn minus(a: i32, b: i32){
    let res: i32 = a-b;
    println!("Результат: {}", res);
}

fn multiply(a: i32, b: i32){
    let res: i32 = a*b;
    println!("Результат: {}", res);
}

fn division(a: i32, b: i32){
    let res: i32 = a/b;
    println!("Результат: {}", res);
}