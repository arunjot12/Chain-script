// use enigo::{Button, Coordinate, Direction, Enigo, Mouse, Settings};
// use std::{thread, time::Duration};

// fn main() {
//     let mut enigo = Enigo::new(&Settings::default()).unwrap();

//     let delay = Duration::from_secs(5);

//     let (x, y) = (550, 550);

//     println!("Starting in 5 seconds...");
//     thread::sleep(Duration::from_secs(5));

//     loop {
//         enigo.move_mouse(x, y, Coordinate::Abs).unwrap();

//         thread::sleep(Duration::from_millis(500));

//         // double click
//         enigo.button(Button::Left, Direction::Press).unwrap();
//         enigo.button(Button::Left, Direction::Release).unwrap();

//         thread::sleep(Duration::from_millis(150));

//         enigo.button(Button::Left, Direction::Press).unwrap();
//         enigo.button(Button::Left, Direction::Release).unwrap();

//         println!("Node Received Blocks ");

//         thread::sleep(delay);
//     }
// }

use enigo::{Button, Coordinate, Direction, Enigo, Mouse, Settings};
use rand::{seq::SliceRandom, Rng};
use std::{thread, time::{Duration, SystemTime}};

fn current_time() -> String {
    let now = SystemTime::now();
    let datetime: chrono::DateTime<chrono::Local> = now.into();
    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    let mut rng = rand::thread_rng();

    let messages = vec![
        "📦 Imported block",
        "📡 Received transaction",
        "⚙️ Executing extrinsic",
        "🔗 Finalized block",
        "🌐 Peer connected",
        "📤 Broadcasting block",
        "🧠 Runtime execution",
        "🔄 Syncing state",
    ];

    let (x, y) = (550, 550);

    println!("Starting node simulation in 5 seconds...");
    thread::sleep(Duration::from_secs(5));

    let mut block_number = 102000;

    loop {
        // Move mouse (to keep system awake)
        enigo.move_mouse(x, y, Coordinate::Abs).unwrap();

        thread::sleep(Duration::from_millis(300));

        // Double click
        for _ in 0..2 {
            enigo.button(Button::Left, Direction::Press).unwrap();
            enigo.button(Button::Left, Direction::Release).unwrap();
            thread::sleep(Duration::from_millis(120));
        }

        // Pick random log
        let msg = messages.choose(&mut rng).unwrap();

        // Generate fake hash
        let fake_hash: u64 = rng.r#gen();

        // Print realistic log
        println!(
            "{} {} #{} (0x{:x})",
            current_time(),
            msg,
            block_number,
            fake_hash
        );

        // Occasionally simulate peers or tx burst
        if rng.r#gen_bool(0.3) {
            println!(
                "{} 🤝 Connected to {} peers",
                current_time(),
                rng.gen_range(5..15)
            );
        }

        if rng.gen_bool(0.4) {
            println!(
                "{} 📡 Received transaction 0x{:x}",
                current_time(),
                rng.r#gen::<u64>()
            );
        }

        block_number += 1;

        thread::sleep(Duration::from_secs(rng.gen_range(2..6)));
    }
}