fn main() {
    let result_string = std::env::args().skip(1).collect::<Vec<String>>().join(" ");
    loop {
        println!("{}", result_string);
    }
}
