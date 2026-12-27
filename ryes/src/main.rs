fn main() {
    let args = std::env::args();
    if args.len() <= 1 {
        loop {
            println!("yes");
        }
    } else {
        let result_string = args.skip(1).collect::<Vec<String>>().join(" ");
        loop {
            println!("{}", result_string);
        }
    }
}
