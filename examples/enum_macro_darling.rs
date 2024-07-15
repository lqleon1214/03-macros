use macros::EnumFormDarling;

#[allow(unused)]
#[derive(Debug, EnumFormDarling)]
enum Direction<T> {
    Up(DirectionUp<T>),
    Down,
}

#[allow(unused)]
#[derive(Debug)]
struct DirectionUp<T> {
    speed: T,
}

impl<T> DirectionUp<T> {
    fn new(speed: T) -> Self {
        Self{speed}
    }
}


fn main() {
    // let up: Direction<i32> = DirectionUp::new(42).into();
    // println!("{:?}", up);
}

