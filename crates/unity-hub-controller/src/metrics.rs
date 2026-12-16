//! Opt-in CPU, memory, and uptime sampling for the Processes page.
//!
//! `sysinfo` is only linked by the controller, so the CLI adapter, the model
//! contract, and the visual layer stay dependency-free.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessMetrics {
    /// `None` until a second sample exists, because CPU is a delta.
    pub cpu_percent: Option<f32>,
    pub memory_bytes: u64,
    pub uptime: Duration,
}

/// One process in the Hub's descendant tree.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessTreeEntry {
    pub pid: u32,
    pub parent: Option<u32>,
    pub depth: usize,
    pub name: String,
    pub command: String,
    pub metrics: Option<ProcessMetrics>,
}

/// Walks descendants of the Hub process on each sample.
///
/// Kept separate from [`Sampler`] so refreshing the whole process table for the
/// tree never disturbs the Editor PID samples.
pub struct TreeSampler {
    system: Option<System>,
    primed: HashSet<u32>,
}

impl Default for TreeSampler {
    fn default() -> Self {
        Self::new()
    }
}

impl TreeSampler {
    pub fn new() -> Self {
        Self {
            system: System::new().ok(),
            primed: HashSet::new(),
        }
    }

    pub fn is_available(&self) -> bool {
        self.system.is_some()
    }

    pub fn reset(&mut self) {
        self.system = System::new().ok();
        self.primed.clear();
    }

    pub fn sample(&mut self, root: u32, include_metrics: bool) -> Vec<ProcessTreeEntry> {
        let Some(system) = self.system.as_mut() else {
            return Vec::new();
        };
        system.refresh_processes(ProcessesToUpdate::All, true);
        let root_pid = Pid::from_u32(root);
        if system.process(root_pid).is_none() {
            return Vec::new();
        }

        let mut children: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut names: HashMap<u32, String> = HashMap::new();
        for (pid, process) in system.processes() {
            let pid_u32 = pid.as_u32();
            names.insert(pid_u32, process.name().to_string_lossy().to_string());
            if let Some(parent) = process.parent() {
                let parent_u32 = parent.as_u32();
                if parent_u32 != pid_u32 {
                    children.entry(parent_u32).or_default().push(pid_u32);
                }
            }
        }
        for list in children.values_mut() {
            list.sort_by(|left, right| {
                names
                    .get(left)
                    .cmp(&names.get(right))
                    .then_with(|| left.cmp(right))
            });
            list.dedup();
        }

        let ordered = ordered_descendants(root, &children);
        let mut entries = Vec::with_capacity(ordered.len());
        let mut current_pids = HashSet::new();
        for (pid, depth) in ordered {
            let Some(process) = system.process(Pid::from_u32(pid)) else {
                continue;
            };
            let name = process.name().to_string_lossy().to_string();
            let command = process
                .cmd()
                .iter()
                .map(|arg| arg.to_string_lossy())
                .collect::<Vec<_>>()
                .join(" ");
            let command = if command.trim().is_empty() {
                name.clone()
            } else {
                command
            };
            let metrics = include_metrics.then(|| ProcessMetrics {
                cpu_percent: self.primed.contains(&pid).then(|| process.cpu_usage()),
                memory_bytes: process.memory(),
                uptime: Duration::from_secs(process.run_time()),
            });
            if include_metrics {
                current_pids.insert(pid);
            }
            entries.push(ProcessTreeEntry {
                pid,
                parent: process.parent().map(|parent| parent.as_u32()),
                depth,
                name,
                command,
                metrics,
            });
        }
        if include_metrics {
            self.primed = current_pids;
        } else {
            self.primed.clear();
        }
        entries
    }
}

fn ordered_descendants(root: u32, children: &BTreeMap<u32, Vec<u32>>) -> Vec<(u32, usize)> {
    const MAX_NODES: usize = 256;
    let mut result = Vec::new();
    let mut visited = HashSet::new();
    let mut stack = vec![(root, 0usize)];
    while let Some((pid, depth)) = stack.pop() {
        if result.len() >= MAX_NODES || !visited.insert(pid) {
            continue;
        }
        result.push((pid, depth));
        if let Some(next) = children.get(&pid) {
            for child in next.iter().rev() {
                if !visited.contains(child) {
                    stack.push((*child, depth + 1));
                }
            }
        }
    }
    result
}

/// Keeps one `System` across ticks: sysinfo needs the previous sample to
/// compute a CPU percentage. The first sample for a PID therefore reports
/// `cpu_percent: None` rather than a misleading zero.
pub struct Sampler {
    system: Option<System>,
    primed: HashSet<u32>,
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            system: System::new().ok(),
            primed: HashSet::new(),
        }
    }

    pub fn sample(&mut self, pids: &[u32]) -> HashMap<u32, ProcessMetrics> {
        if pids.is_empty() {
            self.primed.clear();
            return HashMap::new();
        }

        let Some(system) = self.system.as_mut() else {
            return HashMap::new();
        };

        let system_pids: Vec<Pid> = pids.iter().copied().map(Pid::from_u32).collect();
        system.refresh_processes(ProcessesToUpdate::Some(&system_pids), true);

        let mut samples = HashMap::new();
        for pid in pids {
            let Some(process) = system.process(Pid::from_u32(*pid)) else {
                continue;
            };
            samples.insert(
                *pid,
                ProcessMetrics {
                    cpu_percent: self.primed.contains(pid).then(|| process.cpu_usage()),
                    memory_bytes: process.memory(),
                    uptime: Duration::from_secs(process.run_time()),
                },
            );
        }

        // Vanished processes must not keep a stale "primed" entry that would
        // report a bogus percentage if the PID is reused later.
        self.primed.retain(|pid| pids.contains(pid));
        self.primed.extend(pids.iter().copied());
        samples
    }

    /// Stops sampling; the next enabled sample starts with a fresh system view.
    pub fn reset(&mut self) {
        self.system = System::new().ok();
        self.primed.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_cpu_sample_is_a_placeholder_and_the_second_is_a_percentage() {
        let mut sampler = Sampler::new();
        let pid = std::process::id();

        let first = sampler.sample(&[pid]);
        let first = first.get(&pid).expect("this process should be visible");
        assert_eq!(first.cpu_percent, None);
        assert!(first.memory_bytes > 0);
        assert!(first.uptime.as_secs() < 60);

        std::thread::sleep(Duration::from_millis(20));
        let second = sampler.sample(&[pid]);
        let second = second
            .get(&pid)
            .expect("this process should still be visible");
        assert!(second.cpu_percent.is_some());
    }

    #[test]
    fn a_vanished_process_disappears_without_failing_the_sample() {
        let mut sampler = Sampler::new();
        // PIDs are small integers on every supported platform; this one is not
        // expected to exist.
        let samples = sampler.sample(&[u32::MAX - 1]);
        assert!(samples.is_empty());
    }

    #[test]
    fn clearing_the_pid_list_resets_the_primed_state() {
        let mut sampler = Sampler::new();
        let pid = std::process::id();
        sampler.sample(&[pid]);
        assert!(sampler.primed.contains(&pid));

        sampler.sample(&[]);
        assert!(sampler.primed.is_empty());
    }
    #[test]
    fn tree_sample_includes_the_root_at_depth_zero() {
        let pid = std::process::id();
        let mut sampler = TreeSampler::new();
        let entries = sampler.sample(pid, true);
        assert!(!entries.is_empty());
        assert_eq!(entries[0].pid, pid);
        assert_eq!(entries[0].depth, 0);
        assert!(sampler.is_available());
    }

    #[test]
    fn tree_sample_skips_known_nonexistent_pids() {
        let mut sampler = TreeSampler::new();
        let entries = sampler.sample(u32::MAX - 1, true);
        assert!(entries.is_empty());
    }

    #[test]
    fn metrics_off_returns_structure_without_metrics() {
        let pid = std::process::id();
        let mut sampler = TreeSampler::new();
        let entries = sampler.sample(pid, false);
        let root = entries.iter().find(|entry| entry.pid == pid).expect("root");
        assert!(root.metrics.is_none());
        assert!(sampler.primed.is_empty());
    }

    #[test]
    fn reset_drops_primed_state() {
        let pid = std::process::id();
        let mut sampler = TreeSampler::new();
        sampler.sample(pid, true);
        assert!(sampler.primed.contains(&pid));
        sampler.reset();
        assert!(sampler.primed.is_empty());
        let entries = sampler.sample(pid, true);
        let root = entries.iter().find(|entry| entry.pid == pid).expect("root");
        assert_eq!(root.metrics.as_ref().and_then(|m| m.cpu_percent), None);
    }

    #[test]
    fn ordered_descendants_terminates_on_a_parent_cycle() {
        let mut children = BTreeMap::new();
        children.insert(1, vec![2]);
        children.insert(2, vec![1]);
        let ordered = ordered_descendants(1, &children);
        assert_eq!(ordered, vec![(1, 0), (2, 1)]);
    }

    #[cfg(unix)]
    #[test]
    fn tree_child_appears_indented_and_first_cpu_is_unknown() {
        use std::process::{Command, Stdio};

        let mut child = Command::new("sh")
            .args(["-c", "sleep 5"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn child");
        let child_pid = child.id();
        let mut sampler = TreeSampler::new();
        // Wait briefly for /proc to expose the child.
        let mut entries = Vec::new();
        for _ in 0..50 {
            entries = sampler.sample(std::process::id(), true);
            if entries.iter().any(|entry| entry.pid == child_pid) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let child_entry = entries
            .iter()
            .find(|entry| entry.pid == child_pid)
            .expect("child in tree");
        assert_eq!(child_entry.depth, 1);
        let metrics = child_entry.metrics.as_ref().expect("metrics");
        assert_eq!(metrics.cpu_percent, None, "first sample has no CPU delta");

        let _ = child.kill();
        let _ = child.wait();
    }
}
