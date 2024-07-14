use macros::my_vec;

fn main() {
    let v = my_vec!{1,2,3};
    my_vec![4;1];
    println!("{:?}", v);
}