struct SharedHandler {
    state: i64,
}

impl SharedHandler {
    fn new(seed: i64) -> Self {
        SharedHandler { state: seed }
    }

    fn flush_registry(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 48) % 997;
        }
        count
    }
}

fn main() {
    let obj = SharedHandler::new(48);
    println!("{}", obj.flush_registry(48));
}
