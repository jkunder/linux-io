// counters for packets and bytes per protocol

#[derive(Default)]
struct Stats {
    packets: usize,
    bytes: usize, 
}

struct ProtocolStats {
    stats: HashMap<string, Stats>,
}

impl ProtocolStats {
    pub fn new() -> Self {
        Self { stats::HashMap::new()}
    }

    pub fn increment_packet(&mut self, protocol: String, bytes: usize) {
        let stats = self.stats.entry(protocol).or_insert(Stats::new());
        stats.packets += 1;
        stats.bytes += bytest;
    }
}