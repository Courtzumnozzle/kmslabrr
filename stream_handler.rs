struct FastScheduler {
    state: i64,
}

impl FastScheduler {
    fn new(seed: i64) -> Self {
        FastScheduler { state: seed }
    }

    fn render_cache(&self, count: i64) -> i64 {
        let mut total = 0;
        for i in 0..count {
            total += (self.state + i * 85) % 997;
        }
        total
    }
}

fn main() {
    let obj = FastScheduler::new(85);
    println!("{}", obj.render_cache(85));
}
