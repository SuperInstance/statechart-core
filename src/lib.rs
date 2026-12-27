//! Hierarchical statecharts: nested states, guards, event bubbling,
//! and static analysis (unreachable / dead states) before you run.
//!
//! ```
//! use statechart_core::{Machine, Transition};
//! let mut m = Machine::new();
//! let off = m.add_state("off", None);
//! let on = m.add_state("on", None);
//! m.set_initial(off);
//! m.add_transition(Transition::new(off, on, "toggle"));
//! m.add_transition(Transition::new(on, off, "toggle"));
//! m.start();
//! assert_eq!(m.active_name(), "off");
//! assert!(m.send("toggle"));
//! assert_eq!(m.active_name(), "on");
//! ```
#![forbid(unsafe_code)]
#![allow(
    clippy::needless_range_loop,
    clippy::type_complexity,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::ptr_arg
)]
use std::collections::{HashMap, HashSet, VecDeque};

pub type Context = HashMap<String, i64>;

pub struct Transition {
    pub from: usize,
    pub to: usize,
    pub event: String,
    pub guard: Option<Box<dyn Fn(&Context) -> bool>>,
    pub action: Option<Box<dyn Fn(&mut Context)>>,
}
impl Transition {
    pub fn new(from: usize, to: usize, event: &str) -> Self {
        Self {
            from,
            to,
            event: event.into(),
            guard: None,
            action: None,
        }
    }
    pub fn guard(mut self, g: impl Fn(&Context) -> bool + 'static) -> Self {
        self.guard = Some(Box::new(g));
        self
    }
    pub fn action(mut self, a: impl Fn(&mut Context) + 'static) -> Self {
        self.action = Some(Box::new(a));
        self
    }
}

#[derive(Debug, Clone)]
pub struct Analysis {
    pub unreachable: Vec<String>,
    pub dead: Vec<String>, // reachable, no outgoing transition
}

#[derive(Default)]
pub struct Machine {
    names: Vec<String>,
    parent: Vec<Option<usize>>,
    initial_child: HashMap<usize, usize>,
    root_initial: Option<usize>,
    transitions: Vec<Transition>,
    active: Option<usize>, // leaf
    pub context: Context,
    pub log: Vec<String>,
}
impl Machine {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_state(&mut self, name: &str, parent: Option<usize>) -> usize {
        self.names.push(name.into());
        self.parent.push(parent);
        self.names.len() - 1
    }
    pub fn set_initial(&mut self, state: usize) {
        match self.parent[state] {
            Some(p) => {
                self.initial_child.insert(p, state);
            }
            None => self.root_initial = Some(state),
        }
    }
    pub fn add_transition(&mut self, t: Transition) {
        self.transitions.push(t);
    }
    fn descend(&self, mut s: usize) -> usize {
        while let Some(&c) = self.initial_child.get(&s) {
            s = c;
        }
        s
    }
    pub fn start(&mut self) {
        let root = self
            .root_initial
            .expect("set_initial on a root state first");
        self.active = Some(self.descend(root));
        self.log.push(format!("enter {}", self.active_name()));
    }
    pub fn active_name(&self) -> &str {
        &self.names[self.active.expect("machine not started")]
    }
    /// Full active path root..leaf, e.g. ["on", "playing", "buffering"].
    pub fn active_path(&self) -> Vec<String> {
        let mut path = Vec::new();
        let mut cur = self.active;
        while let Some(s) = cur {
            path.push(self.names[s].clone());
            cur = self.parent[s];
        }
        path.reverse();
        path
    }
    /// Send an event. It bubbles from the leaf up through ancestors;
    /// first transition whose guard passes fires. Returns handled?
    pub fn send(&mut self, event: &str) -> bool {
        let leaf = self.active.expect("machine not started");
        let mut chain = vec![leaf];
        let mut cur = self.parent[leaf];
        while let Some(s) = cur {
            chain.push(s);
            cur = self.parent[s];
        }
        for &src in &chain {
            for ti in 0..self.transitions.len() {
                let t = &self.transitions[ti];
                if t.from != src || t.event != event {
                    continue;
                }
                if let Some(g) = &t.guard {
                    if !g(&self.context) {
                        continue;
                    }
                }
                let to = t.to;
                if let Some(a) = &self.transitions[ti].action {
                    // SAFETY of borrow: action is Fn, context disjoint field
                    let mut ctx = std::mem::take(&mut self.context);
                    a(&mut ctx);
                    self.context = ctx;
                }
                self.active = Some(self.descend(to));
                self.log.push(format!(
                    "{} -{event}-> {}",
                    self.names[src],
                    self.active_name()
                ));
                return true;
            }
        }
        false
    }
    /// Static analysis ignoring guards: unreachable states (no path from
    /// root initial, counting descent into initial children and ancestor
    /// transitions) and dead states (reachable leaf, no outgoing).
    pub fn analyse(&self) -> Analysis {
        let root = self.root_initial.unwrap_or(0);
        let mut seen: HashSet<usize> = HashSet::new();
        let mut q = VecDeque::from([self.descend(root)]);
        while let Some(s) = q.pop_front() {
            if !seen.insert(s) {
                continue;
            }
            // transitions from s or any ancestor of s
            let mut chain = vec![s];
            let mut cur = self.parent[s];
            while let Some(p) = cur {
                chain.push(p);
                cur = self.parent[p];
            }
            for t in &self.transitions {
                if chain.contains(&t.from) {
                    q.push_back(self.descend(t.to));
                }
            }
        }
        let unreachable = (0..self.names.len())
            .filter(|i| {
                !seen.contains(i)
                    && !self.initial_child.values().any(|&c| c == *i)
                    && !seen.iter().any(|&s| {
                        let mut cur = self.parent[s];
                        while let Some(p) = cur {
                            if p == *i {
                                return true;
                            }
                            cur = self.parent[p];
                        }
                        false
                    })
            })
            .map(|i| self.names[i].clone())
            .collect();
        let dead = seen
            .iter()
            .filter(|&&s| {
                let mut chain = vec![s];
                let mut cur = self.parent[s];
                while let Some(p) = cur {
                    chain.push(p);
                    cur = self.parent[p];
                }
                !self.transitions.iter().any(|t| chain.contains(&t.from))
            })
            .map(|&s| self.names[s].clone())
            .collect();
        Analysis { unreachable, dead }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player() -> Machine {
        let mut m = Machine::new();
        let off = m.add_state("off", None);
        let on = m.add_state("on", None);
        let playing = m.add_state("playing", Some(on));
        let paused = m.add_state("paused", Some(on));
        let _orphan = m.add_state("orphan", None);
        m.set_initial(off);
        m.set_initial(playing);
        m.add_transition(Transition::new(off, on, "power"));
        m.add_transition(Transition::new(on, off, "power")); // bubbles from children
        m.add_transition(Transition::new(playing, paused, "pause"));
        m.add_transition(
            Transition::new(paused, playing, "play")
                .guard(|c| c.get("credits").copied().unwrap_or(0) > 0)
                .action(|c| {
                    *c.entry("credits".into()).or_insert(0) -= 1;
                }),
        );
        m
    }
    #[test]
    fn hierarchy_bubbling_and_guard() {
        let mut m = player();
        m.start();
        assert_eq!(m.active_name(), "off");
        assert!(m.send("power"));
        assert_eq!(m.active_path(), vec!["on", "playing"]);
        assert!(m.send("pause"));
        assert!(!m.send("play")); // guard: no credits
        m.context.insert("credits".into(), 2);
        assert!(m.send("play"));
        assert_eq!(m.context["credits"], 1);
        assert!(m.send("power")); // handled by ancestor "on"
        assert_eq!(m.active_name(), "off");
        assert!(!m.send("pause")); // unhandled here
    }
    #[test]
    fn analysis_finds_orphan() {
        let m = player();
        let a = m.analyse();
        assert_eq!(a.unreachable, vec!["orphan".to_string()]);
        assert!(a.dead.is_empty(), "{:?}", a.dead);
    }
    #[test]
    fn dead_state_detected() {
        let mut m = Machine::new();
        let a = m.add_state("a", None);
        let b = m.add_state("b", None);
        m.set_initial(a);
        m.add_transition(Transition::new(a, b, "go"));
        let an = m.analyse();
        assert_eq!(an.dead, vec!["b".to_string()]);
    }
}
