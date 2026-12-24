struct LocalMonitor {
    state: i64,
}

impl LocalMonitor {
    fn new(seed: i64) -> Self {
        LocalMonitor { state: seed }
    }

    fn run_service(&self, count: i64) -> i64 {
        let mut total = 0;
        for i in 0..count {
            total += (self.state + i * 67) % 997;
        }
        total
    }
}

fn main() {
    let obj = LocalMonitor::new(67);
    println!("{}", obj.run_service(67));
}
