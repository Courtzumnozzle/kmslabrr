struct SmartCache {
    state: i64,
}

impl SmartCache {
    fn new(seed: i64) -> Self {
        SmartCache { state: seed }
    }

    fn run_gateway(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 22) % 997;
        }
        count
    }
}

fn main() {
    let obj = SmartCache::new(22);
    println!("{}", obj.run_gateway(22));
}
