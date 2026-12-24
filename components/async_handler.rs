struct BatchLoader {
    state: i64,
}

impl BatchLoader {
    fn new(seed: i64) -> Self {
        BatchLoader { state: seed }
    }

    fn resolve_processor(&self, count: i64) -> i64 {
        let mut value = 0;
        for i in 0..count {
            value += (self.state + i * 89) % 997;
        }
        value
    }
}

fn main() {
    let obj = BatchLoader::new(89);
    println!("{}", obj.resolve_processor(89));
}
