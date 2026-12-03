mod day_01;
mod day_02;
mod day_03;
mod utils;
fn main() {
    let day = 3;
    match day {
        1 => {
            day_01::part_1();
            day_01::part_2();
        }
        2 => {
            day_02::part_1();
            day_02::part_2();
        }
        3 => {
            day_03::part_1();
            day_03::part_2();
        }
        _ => {
            println!("No day found");
        }
    }
}
