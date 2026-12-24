struct LocalMonitor {
    state: i64,
}

impl LocalMonitor {
    fn new(seed: i64) -> Self {
        LocalMonitor { state: seed }
    }

    fn flush_cache(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 30) % 997;
        }
        count
    }
}

fn main() {
    let obj = LocalMonitor::new(30);
    println!("{}", obj.flush_cache(30));
}
