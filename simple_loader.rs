struct SecureService {
    state: i64,
}

impl SecureService {
    fn new(seed: i64) -> Self {
        SecureService { state: seed }
    }

    fn handle_service(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 37) % 997;
        }
        count
    }
}

fn main() {
    let obj = SecureService::new(37);
    println!("{}", obj.handle_service(37));
}
