mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod utils;
fn main() {
    let day = 4;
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
        4 => {
            day_04::part_1();
            day_04::part_2();
        }
        _ => {
            println!("No day found");
        }
    }
}
