mod day_01;
mod day_02;
fn main() {
    let day = 2;
    if day == 1 {
        day_01::part_1();
        day_01::part_2();
    } else {
        day_02::part_1();
        day_02::part_2();
    }
}
