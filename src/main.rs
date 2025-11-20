use std::io;

fn main() {
    println!("Hello, world!");

    loop {
        println!("What are you converting between?\n[1]: F->C\n[2]: C->F");
        let unit_choice = read_int_from_cl(1, 2);

        if unit_choice == 1 {
            println!("What is your temperature?");
            let temp = read_int_from_cl(i32::MIN, i32::MAX);
            let temp: f64 = (temp - 32) as f64 * (5.0 / 9.0);
            println!("That is {temp} C");
        } else {
            println!("What is your temperature?");
            let temp = read_int_from_cl(i32::MIN, i32::MAX);
            let temp: f64 = (temp as f64 * (9.0 / 5.0)) + 32.0;
            println!("That is {temp} F");
        }

        println!("Go again?\n[1]: Yes\n[2]: No");
        let go_again = read_int_from_cl(1, 2);
        if go_again == 2 {
            break;
        };
    }
}

fn read_int_from_cl(lower_bound: i32, upper_bound: i32) -> i32 {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("cannot read from cl!");
        match input.trim().parse() {
            Ok(num) if (lower_bound..=upper_bound).contains(&num) => {
                return num;
            }
            Ok(_) => {
                println!("number not in range {upper_bound} - {lower_bound}!");
                continue;
            }
            Err(_) => {
                println!("enter a number!");
                continue;
            }
        };
    }
}
