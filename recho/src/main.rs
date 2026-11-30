fn main() {
    for (i, arg) in std::env::args().skip(1).enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", arg);
    }
    println!();
}
