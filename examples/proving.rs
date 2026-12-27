use statechart_core::{Machine, Transition};
fn main() {
    let mut m = Machine::new();
    let off = m.add_state("off", None);
    let on = m.add_state("on", None);
    let playing = m.add_state("playing", Some(on));
    let paused = m.add_state("paused", Some(on));
    m.set_initial(off);
    m.set_initial(playing);
    m.add_transition(Transition::new(off, on, "power"));
    m.add_transition(Transition::new(on, off, "power"));
    m.add_transition(Transition::new(playing, paused, "pause"));
    m.add_transition(Transition::new(paused, playing, "play"));
    let a = m.analyse();
    m.start();
    for ev in ["power", "pause", "play", "power"] {
        m.send(ev);
    }
    println!(
        "final={} unreachable={} dead={} log={:?}",
        m.active_name(),
        a.unreachable.len(),
        a.dead.len(),
        m.log
    );
}
