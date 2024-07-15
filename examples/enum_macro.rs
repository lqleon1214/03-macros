use macros::EnumForm;

#[allow(unused)]
#[derive(Debug, EnumForm)]
enum Direction {
    Up(DirectionUp),
    Down,
}

#[allow(unused)]
#[derive(Debug)]
struct DirectionUp {
    speed: u32,
}

impl DirectionUp {
    fn new(speed: u32) -> Self {
        Self{speed}
    }
}


fn main() {
    let up: Direction = DirectionUp::new(42).into();
    println!("{:?}", up);
}

