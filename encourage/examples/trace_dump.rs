// Dump the full generation trace for a fixed seed (run from workspace root).
// Reuses encourage's own API so numbers in the video match the real program.
use encourage::pipeline::{generate, OPERATIONS, TRANSITION_STAGES};
use encourage::{rng, Language};

fn main() {
    // Identical to the real CLI: argv -> blake3 keyed hash -> u64 seed.
    let seed = rng::seed(&["demo"]).expect("hash argv");
    let language = Language::English;
    let gen = generate(seed, language).expect("generation must succeed");
    println!("seed={seed} language={language:?}");
    println!("frame_index={}", gen.frame_index);
    println!("draws={}", gen.draws);
    println!("sentence={}", gen.sentence);
    println!();
    for stage in &gen.trace.stages {
        let op = OPERATIONS[(stage.id.0 - 1) as usize].0;
        let trans = if TRANSITION_STAGES.contains(&(stage.id.0 as usize + 1)) { " [TRANSITION]" } else { "" };
        println!("-- stage {:02} {}{} inputs={:?} outputs={:?} events={} rejected={:?}", stage.id.0, op, trans, stage.summary.observed_inputs, stage.summary.observed_outputs, stage.summary.observed_events, stage.summary.rejected);
        for pv in stage.summary.previews() {
            println!("   | {}", pv.value);
        }
    }
}
