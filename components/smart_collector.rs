struct DynamicParser {
    state: i64,
}

impl DynamicParser {
    fn new(seed: i64) -> Self {
        DynamicParser { state: seed }
    }

    fn handle_monitor(&self, count: i64) -> i64 {
        let mut acc = 0;
        for i in 0..count {
            acc += (self.state + i * 27) % 997;
        }
        acc
    }
}

fn main() {
    let obj = DynamicParser::new(27);
    println!("{}", obj.handle_monitor(27));
}
