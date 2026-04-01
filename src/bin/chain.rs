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

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    let mut rng = rand::thread_rng();

    let modules = vec![
        "system", "babe", "grandpa", "txpool", "network", "evm", "runtime",
    ];

    let actions = vec![
        "ExtrinsicSuccess",
        "ExtrinsicFailed",
        "Imported block",
        "Finalized block",
        "ethTransact",
        "Syncing",
        "Block proposal",
    ];

    let log_levels = vec!["INFO", "DEBUG", "WARN"];

    let (x, y) = (550, 550);

    println!("🚀 Starting blockchain node...");
    thread::sleep(Duration::from_secs(2));
    println!("🔗 Loading chain spec...");
    thread::sleep(Duration::from_secs(1));
    println!("🌐 Connecting to peers...");
    thread::sleep(Duration::from_secs(1));
    println!("🤝 Connected to {} peers", rng.gen_range(5..15));
    println!("✅ Node started successfully\n");

    thread::sleep(Duration::from_secs(2));

    let mut block_number = 102000;

    loop {
        // Keep system active
        enigo.move_mouse(x, y, Coordinate::Abs).unwrap();

        thread::sleep(Duration::from_millis(300));

        // Double click
        for _ in 0..2 {
            enigo
                .button(Button::Left, Direction::Press)
                .unwrap();
            enigo
                .button(Button::Left, Direction::Release)
                .unwrap();
            thread::sleep(Duration::from_millis(120));
        }

        let module = modules.choose(&mut rng).unwrap();
        let action = actions.choose(&mut rng).unwrap();
        let level = log_levels.choose(&mut rng).unwrap();

        let hash: u64 = rand::random();

        println!(
            "{} [{}] {}::{} #{} (0x{:x})",
            current_time(),
            level,
            module,
            action,
            block_number,
            hash
        );

        // Substrate extrinsic result
        if rng.gen_bool(0.4) {
            println!(
                "{} [DEBUG] system.ExtrinsicSuccess weight={} proof_size={}",
                current_time(),
                rng.gen_range(100_000_000..500_000_000),
                rng.gen_range(1000..5000)
            );
        }

        // EVM transaction
        if rng.gen_bool(0.5) {
            println!(
                "{} [INFO] evm.ethTransact from=0x{:x} gas={} success=true",
                current_time(),
                rand::random::<u64>(),
                rng.gen_range(21000..200000)
            );
        }

        // Peer updates
        if rng.gen_bool(0.3) {
            println!(
                "{} [INFO] network: Connected peers={}",
                current_time(),
                rng.gen_range(5..20)
            );
        }

        // GRANDPA finality
        if rng.gen_bool(0.4) {
            println!(
                "{} [INFO] grandpa: Finalized block #{}",
                current_time(),
                block_number
            );
        }

        // BABE block production
        if rng.gen_bool(0.4) {
            println!(
                "{} [DEBUG] babe: Produced block #{}",
                current_time(),
                block_number
            );
        }

        // Txpool spam (realistic burst)
        if rng.gen_bool(0.3) {
            for _ in 0..rng.gen_range(2..5) {
                println!(
                    "{} [DEBUG] txpool: Pending tx 0x{:x}",
                    current_time(),
                    rand::random::<u64>()
                );
            }
        }

        // Warning (important for realism)
        if rng.gen_bool(0.1) {
            println!(
                "{} [WARN] txpool: Transaction dropped (low priority)",
                current_time()
            );
        }

        // Rare error
        if rng.gen_bool(0.05) {
            println!(
                "{} [ERROR] runtime: Execution failed: OutOfGas",
                current_time()
            );
        }

        block_number += 1;

        thread::sleep(Duration::from_secs(rng.gen_range(2..5)));
    }
}