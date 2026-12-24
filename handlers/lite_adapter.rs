struct SimpleFactory {
    state: i64,
}

impl SimpleFactory {
    fn new(seed: i64) -> Self {
        SimpleFactory { state: seed }
    }

    fn flush_controller(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 31) % 997;
        }
        result
    }
}

fn main() {
    let obj = SimpleFactory::new(31);
    println!("{}", obj.flush_controller(31));
}
