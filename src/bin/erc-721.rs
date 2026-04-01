use enigo::{Button, Coordinate, Direction, Enigo, Mouse, Settings};
use rand::{seq::SliceRandom, Rng};
use std::{
    thread,
    time::{Duration, SystemTime},
};

fn current_time() -> String {
    let now = SystemTime::now();
    let datetime: chrono::DateTime<chrono::Local> = now.into();
    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn random_hash() -> String {
    format!("0x{:x}", rand::random::<u128>())
}

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    let mut rng = rand::thread_rng();

    let modules = vec![
        "system", "babe", "grandpa", "txpool", "network",
        "evm", "runtime", "rpc", "db", "sync"
    ];

    let log_levels = vec!["INFO", "DEBUG", "WARN", "ERROR"];

    let (x, y) = (550, 550);

    println!("🚀 Booting Quantova Node...");
    thread::sleep(Duration::from_secs(1));
    println!("📦 Loading runtime WASM...");
    thread::sleep(Duration::from_secs(1));
    println!("🔗 Initializing consensus (BABE + GRANDPA)...");
    thread::sleep(Duration::from_secs(1));
    println!("🌐 Connecting to bootnodes...");
    println!("🤝 Connected peers: {}", rng.gen_range(6..18));
    println!("✅ Node is LIVE 🚀\n");

    let mut block_number = 500000;

    loop {
        // Keep system active
        enigo.move_mouse(x, y, Coordinate::Abs).unwrap();

        thread::sleep(Duration::from_millis(300));

        // Click simulation
        for _ in 0..2 {
            enigo.button(Button::Left, Direction::Press).unwrap();
            enigo.button(Button::Left, Direction::Release).unwrap();
            thread::sleep(Duration::from_millis(100));
        }

        let module = modules.choose(&mut rng).unwrap();
        let level = log_levels.choose(&mut rng).unwrap();

        println!(
            "{} [{}] {}: heartbeat block=#{}",
            current_time(),
            level,
            module,
            block_number
        );

        // 🔹 Block Import
        if rng.gen_bool(0.6) {
            println!(
                "{} [INFO] sync: Imported block #{} ({})",
                current_time(),
                block_number,
                random_hash()
            );
        }

        // 🔹 Fork Detection
        if rng.gen_bool(0.1) {
            println!(
                "{} [WARN] sync: Fork detected at block #{} switching chain...",
                current_time(),
                block_number - 2
            );
        }

        // 🔹 Finality Lag
        if rng.gen_bool(0.2) {
            println!(
                "{} [WARN] grandpa: Finality lag detected ({} blocks behind)",
                current_time(),
                rng.gen_range(2..10)
            );
        }

        // 🔹 Validator Activity
        if rng.gen_bool(0.4) {
            println!(
                "{} [INFO] babe: Slot claimed by validator 0x{:x}",
                current_time(),
                rand::random::<u64>()
            );
        }

        // 🔹 Slashing warning
        if rng.gen_bool(0.05) {
            println!(
                "{} [ERROR] staking: Validator slashed! equivocation detected",
                current_time()
            );
        }

        // 🔹 Runtime Execution Time
        if rng.gen_bool(0.5) {
            println!(
                "{} [DEBUG] runtime: Block execution time={}ms",
                current_time(),
                rng.gen_range(50..300)
            );
        }

        // 🔹 Database writes
        if rng.gen_bool(0.4) {
            println!(
                "{} [DEBUG] db: RocksDB write ops={} read ops={}",
                current_time(),
                rng.gen_range(10..100),
                rng.gen_range(20..150)
            );
        }

        // 🔹 RPC Requests
        if rng.gen_bool(0.5) {
            println!(
                "{} [INFO] rpc: eth_call from=0x{:x} gas={} result=success",
                current_time(),
                rand::random::<u64>(),
                rng.gen_range(21000..100000)
            );
        }

        // 🔹 EVM Gas Spike Warning
        if rng.gen_bool(0.1) {
            println!(
                "{} [WARN] evm: High gas usage detected gas={} ",
                current_time(),
                rng.gen_range(150000..500000)
            );
        }

        // 🔹 Txpool congestion
        if rng.gen_bool(0.3) {
            println!(
                "{} [WARN] txpool: Pool size high count={}",
                current_time(),
                rng.gen_range(1000..5000)
            );
        }

        // 🔹 Sync Progress
        if rng.gen_bool(0.3) {
            println!(
                "{} [INFO] sync: Syncing... target=#{} current=#{}",
                current_time(),
                block_number + rng.gen_range(50..200),
                block_number
            );
        }

        // 🔹 Peer Drop
        if rng.gen_bool(0.1) {
            println!(
                "{} [WARN] network: Peer disconnected id=0x{:x}",
                current_time(),
                rand::random::<u32>()
            );
        }

        // 🔹 Memory usage
        if rng.gen_bool(0.3) {
            println!(
                "{} [DEBUG] system: Memory usage={}MB CPU={}%",
                current_time(),
                rng.gen_range(500..2000),
                rng.gen_range(10..90)
            );
        }

        // 🔹 Rare panic-like error
        if rng.gen_bool(0.03) {
            println!(
                "{} [ERROR] runtime: Panic occurred at module=Balances overflow",
                current_time()
            );
        }

        block_number += 1;

        thread::sleep(Duration::from_secs(rng.gen_range(2..4)));
    }
}