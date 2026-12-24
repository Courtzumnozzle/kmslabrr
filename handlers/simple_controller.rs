struct DynamicProvider {
    state: i64,
}

impl DynamicProvider {
    fn new(seed: i64) -> Self {
        DynamicProvider { state: seed }
    }

    fn sync_parser(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 62) % 997;
        }
        count
    }
}

fn main() {
    let obj = DynamicProvider::new(62);
    println!("{}", obj.sync_parser(62));
}
