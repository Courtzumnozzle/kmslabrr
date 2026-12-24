struct SharedAdapter {
    state: i64,
}

impl SharedAdapter {
    fn new(seed: i64) -> Self {
        SharedAdapter { state: seed }
    }

    fn handle_dispatcher(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 23) % 997;
        }
        result
    }
}

fn main() {
    let obj = SharedAdapter::new(23);
    println!("{}", obj.handle_dispatcher(23));
}
