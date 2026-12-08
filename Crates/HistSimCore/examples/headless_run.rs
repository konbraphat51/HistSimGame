//! Runs the 1840 scenario without a UI and prints a summary every 10 years (balancing aid).

use histsim_core::scenario;

fn main() {
    let mut world = scenario::build_1840(scenario::ZOMIA, 7);
    while !world.is_over() {
        if world.month == 1 && world.year % 10 == 0 {
            println!("== {} ==", world.year);
            for (id, p) in world.polities.iter().enumerate() {
                println!(
                    "{:<18} {:<19} pop {:>6.1} stab {:.2} tech {:.2} sat [{:.2} {:.2} {:.2}] alloc [{:.2} {:.2} {:.2}] specie {:>6.1}",
                    p.name,
                    p.regime.active.name(),
                    world.population(id),
                    p.stability,
                    p.tech,
                    p.satisfaction[0],
                    p.satisfaction[1],
                    p.satisfaction[2],
                    p.regime.vector.alloc[0],
                    p.regime.vector.alloc[1],
                    p.regime.vector.alloc[2],
                    p.specie
                );
            }
            println!("channels: {}", world.channels.len());
        }
        world.tick();
    }
    println!("--- notable log ---");
    for entry in world
        .log
        .iter()
        .filter(|e| {
            e.text.contains("REVOLUTION")
                || e.text.contains("regime has become")
                || e.text.contains("panic")
        })
        .take(30)
    {
        println!("{}-{:02} {}", entry.year, entry.month, entry.text);
    }
    println!("log entries: {}", world.log.len());
}
