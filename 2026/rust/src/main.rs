mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod utils;
use std::time::Instant;

fn main() {
    for day in 5..=u8::MAX {
        println!("Day: {day}");
        let start = Instant::now();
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
            5 => {
                day_05::part_1();
                day_05::part_2();
            }
            _ => {
                break;
            }
        }
        let duration = start.elapsed();
        println!("Time elapsed: {:?}", duration);
        println!("==============================");
    }
}
