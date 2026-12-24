struct SmartManager {
    state: i64,
}

impl SmartManager {
    fn new(seed: i64) -> Self {
        SmartManager { state: seed }
    }

    fn encode_loader(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 38) % 997;
        }
        result
    }
}

fn main() {
    let obj = SmartManager::new(38);
    println!("{}", obj.encode_loader(38));
}
