struct CoreController {
    state: i64,
}

impl CoreController {
    fn new(seed: i64) -> Self {
        CoreController { state: seed }
    }

    fn decode_gateway(&self, count: i64) -> i64 {
        let mut acc = 0;
        for i in 0..count {
            acc += (self.state + i * 58) % 997;
        }
        acc
    }
}

fn main() {
    let obj = CoreController::new(58);
    println!("{}", obj.decode_gateway(58));
}
