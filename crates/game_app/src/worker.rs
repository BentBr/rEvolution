//! Fast-forward on its own thread: the window stays free while generations are simulated.
//!
//! The worker takes the whole [`Lab`], runs generation after generation, and hands the
//! lab back when its goal is reached or it is told to stop. In between it keeps one
//! status (counters and chart) up to date for the window to show. No Bevy in here.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{Builder, JoinHandle};

use domain_i18n::Locale;

use crate::lab::{Lab, Playback};
use crate::readout::{Summary, summary};
use crate::shell::Notice;

/// When a fast-forward ends by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Goal {
    /// At the first generation in which a full population survived.
    Adapted,
    /// After this many generations, whoever survives.
    Generations(u32),
}

impl Goal {
    pub(crate) const fn of(playback: Playback) -> Self {
        match playback.left {
            Some(generations) => Self::Generations(generations),
            None => Self::Adapted,
        }
    }

    const fn left(self) -> Option<u32> {
        match self {
            Self::Adapted => None,
            Self::Generations(left) => Some(left),
        }
    }
}

/// What the window shows while the worker runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Status {
    /// Generations still to run, for a counted fast-forward.
    pub(crate) left: Option<u32>,
    /// The counters and the chart, in the player's language.
    pub(crate) summary: Summary,
}

/// The lab after a fast-forward, and what to tell the player: `None` when it was
/// stopped before reaching its goal.
#[derive(Debug)]
pub(crate) struct Finished {
    pub(crate) lab: Lab,
    pub(crate) notice: Option<Notice>,
}

fn status(lab: &Lab, goal: Goal, locale: Locale) -> Status {
    Status { left: goal.left(), summary: summary(lab, goal.left(), locale) }
}

/// Runs generations until `goal` is reached or `stop` is set, calling `report` with
/// the lab after every generation.
fn run(
    mut lab: Lab,
    mut goal: Goal,
    stop: &AtomicBool,
    mut report: impl FnMut(&Lab, Goal),
) -> Finished {
    loop {
        if goal == Goal::Generations(0) {
            let reached = lab.experiment().chronicle().generations();
            return Finished { lab, notice: Some(Notice::FastDone(reached)) };
        }
        if stop.load(Ordering::Relaxed) {
            return Finished { lab, notice: None };
        }
        match goal {
            Goal::Adapted => {
                if let Some(record) = lab.fast_forward(1) {
                    return Finished { lab, notice: Some(Notice::AllSurvived(record.generation)) };
                }
            }
            Goal::Generations(left) => {
                lab.skip(1);
                goal = Goal::Generations(left.saturating_sub(1));
            }
        }
        report(&lab, goal);
    }
}

/// A fast-forward in progress on its own thread.
#[derive(Debug)]
pub(crate) struct Worker {
    stop: Arc<AtomicBool>,
    status: Arc<Mutex<Status>>,
    thread: JoinHandle<Option<Finished>>,
}

impl Worker {
    /// Hands `lab` to a new thread that fast-forwards it towards `goal`.
    ///
    /// # Errors
    /// The lab, untouched, when the system has no thread to give.
    pub(crate) fn start(lab: Lab, goal: Goal, locale: Locale) -> Result<Self, Box<Lab>> {
        let stop = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Mutex::new(status(&lab, goal, locale)));
        // The lab travels through a channel, so it is still ours if the thread never starts.
        let (hand_over, received) = channel::<Lab>();
        let (flag, board) = (Arc::clone(&stop), Arc::clone(&shared));
        let work = move || {
            // The sender only goes away without sending if the lab went back to the caller.
            let received_lab = received.recv().ok()?;
            Some(run(received_lab, goal, &flag, |now, left| {
                // try_lock: never wait for the window; the next generation reports again.
                if let Ok(mut current) = board.try_lock() {
                    *current = status(now, left, locale);
                }
            }))
        };
        let spawned = Builder::new().name("fast-forward".to_owned()).spawn(work);
        match spawned {
            Ok(thread) => match hand_over.send(lab) {
                Ok(()) => Ok(Self { stop, status: shared, thread }),
                Err(returned) => Err(Box::new(returned.0)),
            },
            Err(_) => Err(Box::new(lab)),
        }
    }

    /// The latest counters.
    pub(crate) fn status(&self) -> Status {
        self.status.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Whether the goal was reached: [`Worker::finish`] then returns at once.
    pub(crate) fn is_done(&self) -> bool {
        self.thread.is_finished()
    }

    /// Stops the fast-forward and takes the lab back. Waits for the generation being
    /// simulated to end - never longer. `None` only if the worker thread died.
    pub(crate) fn finish(self) -> Option<Finished> {
        self.stop.store(true, Ordering::Relaxed);
        self.thread.join().ok().flatten()
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::{Experiment, ExperimentConfig};
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;

    use super::*;

    fn config() -> ExperimentConfig {
        // Founders already at capacity on the open plain: total adaptation comes quickly.
        ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 20,
            reproduction: Reproduction { carrying_capacity: 20, ..Reproduction::default() },
            ..ExperimentConfig::default()
        }
    }

    fn done(worker: Worker) -> Finished {
        while !worker.is_done() {
            std::thread::yield_now();
        }
        worker.finish().expect("the worker hands the lab back")
    }

    #[test]
    fn a_counted_fast_forward_runs_exactly_its_generations_like_the_command_line() {
        let worker = Worker::start(Lab::new(1, config()), Goal::Generations(40), Locale::En)
            .expect("a thread");
        let finished = done(worker);
        assert_eq!(finished.notice, Some(Notice::FastDone(40)), "it says where it ended");
        let mut headless = Experiment::new(config());
        for _ in 0..40 {
            headless.advance();
        }
        assert_eq!(
            finished.lab.experiment().chronicle(),
            headless.chronicle(),
            "the same history as without a worker thread"
        );
        assert_eq!(finished.lab.generation().tick(), 0, "left at a generation boundary");
    }

    #[test]
    fn fast_forward_until_adapted_stops_at_the_first_generation_all_survive() {
        let worker =
            Worker::start(Lab::new(1, config()), Goal::Adapted, Locale::En).expect("a thread");
        let finished = done(worker);
        let latest = *finished.lab.experiment().chronicle().latest().expect("a generation");
        assert!(latest.is_total_adaptation(), "it stopped where everyone survived: {latest:?}");
        assert_eq!(
            finished.notice,
            Some(Notice::AllSurvived(latest.generation)),
            "and names that generation"
        );
    }

    #[test]
    fn stopping_returns_the_lab_at_a_generation_boundary_without_a_notice() {
        let worker = Worker::start(Lab::new(1, config()), Goal::Generations(u32::MAX), Locale::En)
            .expect("a thread");
        while worker.status().left == Some(u32::MAX) {
            std::thread::yield_now();
        }
        let status = worker.status();
        assert!(
            status.summary.title.starts_with("Fast-forward: ")
                && status.summary.title.contains("more generations"),
            "the counters are kept up to date: {}",
            status.summary.title
        );
        assert!(status.summary.generation.starts_with("generation "), "where it is");
        assert!(!worker.is_done(), "still running");
        let finished = worker.finish().expect("the lab comes back");
        assert_eq!(finished.notice, None, "stopped by the player: nothing to announce");
        assert!(finished.lab.experiment().chronicle().generations() >= 1, "some generations ran");
        assert_eq!(finished.lab.generation().tick(), 0, "at a generation boundary");
    }

    #[test]
    fn a_goal_of_no_generations_ends_at_once_and_the_goal_follows_the_playback() {
        let stop = AtomicBool::new(false);
        let finished = run(Lab::new(1, config()), Goal::Generations(0), &stop, |_, _| {});
        assert_eq!(finished.notice, Some(Notice::FastDone(0)), "nothing was simulated");
        let counted = Playback { left: Some(7), ..Playback::default() };
        assert_eq!(Goal::of(counted), Goal::Generations(7), "a typed number is the goal");
        assert_eq!(Goal::of(Playback::default()), Goal::Adapted, "otherwise: until all survive");
        stop.store(true, Ordering::Relaxed);
        let stopped = run(Lab::new(1, config()), Goal::Adapted, &stop, |_, _| {});
        assert_eq!(stopped.notice, None, "a stop set before the start runs nothing");
        assert_eq!(stopped.lab.experiment().chronicle().generations(), 0, "no generation");
    }
}
