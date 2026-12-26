//! Fast-forward on its own thread: the window stays free while generations are simulated.
//!
//! The worker takes the whole [`Lab`], runs generation after generation, and hands the
//! lab back when its goal is reached or it is told to stop. In between it keeps one
//! status (counters and chart) up to date for the window to show. No Bevy in here.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{Builder, JoinHandle};

use domain_chronicle::GenerationRecord;
use domain_genetics::Genome;
use domain_i18n::Locale;

use crate::lab::{Lab, Playback};
use crate::readout::{Summary, summary};
use crate::shell::{ASK_FROM, Notice};

/// When a fast-forward ends by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Goal {
    /// At the next generation in which a full population survives - after one in which
    /// it did not: a population that is adapted already runs on until it has lost
    /// that and found it again.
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

/// What a fast-forward does when a lineage dies out and a saved experiment could take
/// over - from the extinction on at which the game would ask.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) enum Takeover {
    /// Random founders, as always.
    #[default]
    Never,
    /// The fast-forward ends there, so that the player can be asked.
    Ask,
    /// The Evolies of the saved experiment of this name take over, without asking.
    Always(String, Vec<Genome>),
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

/// Whether the latest generation of `lab` left something to adapt to: only then does
/// the next full house end a fast-forward towards [`Goal::Adapted`].
fn is_unadapted(lab: &Lab) -> bool {
    lab.experiment().chronicle().latest().is_none_or(|record| !record.is_total_adaptation())
}

/// Runs generations until `goal` is reached or `stop` is set, calling `report` with
/// the lab after every generation.
fn run(
    mut lab: Lab,
    mut goal: Goal,
    takeover: &Takeover,
    stop: &AtomicBool,
    mut report: impl FnMut(&Lab, Goal),
) -> Finished {
    let mut unadapted = is_unadapted(&lab);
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
                let adapted = lab.skip(1).filter(GenerationRecord::is_total_adaptation);
                if let Some(record) = adapted.filter(|_| unadapted) {
                    return Finished { lab, notice: Some(Notice::AllSurvived(record.generation)) };
                }
                unadapted = adapted.is_none();
            }
            Goal::Generations(left) => {
                lab.skip(1);
                goal = Goal::Generations(left.saturating_sub(1));
            }
        }
        if lab.died_out() && lab.experiment().chronicle().extinctions() >= ASK_FROM {
            match takeover {
                Takeover::Never => {}
                // The lab goes back with the extinction unanswered: the window asks.
                Takeover::Ask => return Finished { lab, notice: None },
                Takeover::Always(from, founders) => lab.refound(from, founders.clone()),
            }
        }
        report(&lab, goal);
    }
}

/// Summing up a history takes time in proportion to its length. With one summary per
/// this many generations of history, summing up stays a small share of the work.
const HISTORY_PER_SUMMARY: u32 = 2_000;

/// How many generations lie between two summaries after `generations` of history:
/// every one at first, fewer the longer the history is.
const fn pace(generations: u32) -> u32 {
    let pace = generations / HISTORY_PER_SUMMARY;
    if pace == 0 { 1 } else { pace }
}

/// A fast-forward in progress on its own thread.
#[derive(Debug)]
pub(crate) struct Worker {
    stop: Arc<AtomicBool>,
    /// Set when the window has read the status: only then is a new one worth making.
    /// Without it a long experiment would be summed up after every generation.
    read: Arc<AtomicBool>,
    status: Arc<Mutex<Status>>,
    thread: JoinHandle<Option<Finished>>,
}

impl Worker {
    /// Hands `lab` to a new thread that fast-forwards it towards `goal`.
    ///
    /// # Errors
    /// The lab, untouched, when the system has no thread to give.
    pub(crate) fn start(
        lab: Lab,
        goal: Goal,
        takeover: Takeover,
        locale: Locale,
    ) -> Result<Self, Box<Lab>> {
        let stop = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Mutex::new(status(&lab, goal, locale)));
        // The lab travels through a channel, so it is still ours if the thread never starts.
        let (hand_over, received) = channel::<Lab>();
        let read = Arc::new(AtomicBool::new(true));
        let (flag, board, wanted) = (Arc::clone(&stop), Arc::clone(&shared), Arc::clone(&read));
        let work = move || {
            // The sender only goes away without sending if the lab went back to the caller.
            let received_lab = received.recv().ok()?;
            let mut unreported = 0_u32;
            Some(run(received_lab, goal, &takeover, &flag, |now, left| {
                unreported = unreported.saturating_add(1);
                let due = unreported >= pace(now.experiment().chronicle().generations());
                if !due || !wanted.swap(false, Ordering::Relaxed) {
                    return;
                }
                // try_lock: never wait for the window; the next generation reports again.
                if let Ok(mut current) = board.try_lock() {
                    *current = status(now, left, locale);
                    unreported = 0;
                } else {
                    wanted.store(true, Ordering::Relaxed);
                }
            }))
        };
        let spawned = Builder::new().name("fast-forward".to_owned()).spawn(work);
        match spawned {
            Ok(thread) => match hand_over.send(lab) {
                Ok(()) => Ok(Self { stop, read, status: shared, thread }),
                Err(returned) => Err(Box::new(returned.0)),
            },
            Err(_) => Err(Box::new(lab)),
        }
    }

    /// The latest counters. Reading them asks the worker for newer ones.
    pub(crate) fn status(&self) -> Status {
        let status = self.status.lock().unwrap_or_else(PoisonError::into_inner).clone();
        self.read.store(true, Ordering::Relaxed);
        status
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
        let worker = Worker::start(
            Lab::new(1, config()),
            Goal::Generations(40),
            Takeover::Never,
            Locale::En,
        )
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
            Worker::start(Lab::new(1, config()), Goal::Adapted, Takeover::Never, Locale::En)
                .expect("a thread");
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
    fn an_adapted_population_runs_on_until_it_is_adapted_again() {
        // Bug: with everyone surviving already, "until all survive" ended after one
        // generation - the next full house, which was simply the next generation.
        let first = done(
            Worker::start(Lab::new(1, config()), Goal::Adapted, Takeover::Never, Locale::En)
                .unwrap(),
        );
        let reached = first.lab.experiment().chronicle().generations();
        let again =
            done(Worker::start(first.lab, Goal::Adapted, Takeover::Never, Locale::En).unwrap());
        let records = again.lab.experiment().chronicle().records();
        let since: Vec<bool> = records
            .iter()
            .filter(|record| record.generation > reached)
            .map(GenerationRecord::is_total_adaptation)
            .collect();
        assert_eq!(since.last(), Some(&true), "it ends on a generation everyone survived");
        assert!(since.contains(&false), "and only after one that not everyone survived");
        let lost = since.iter().position(|adapted| !adapted).expect("a loss");
        assert_eq!(
            since.iter().skip(lost).filter(|adapted| **adapted).count(),
            1,
            "the first full house after the loss ends it: {since:?}"
        );
        assert_eq!(
            again.notice,
            Some(Notice::AllSurvived(records.last().expect("a generation").generation)),
            "and it names that generation"
        );
    }

    #[test]
    fn the_counters_are_summed_up_only_when_somebody_reads_them() {
        let worker = Worker::start(
            Lab::new(1, config()),
            Goal::Generations(u32::MAX),
            Takeover::Never,
            Locale::En,
        )
        .expect("a thread");
        while worker.status().left == Some(u32::MAX) {
            std::thread::yield_now();
        }
        // Nobody reads: after at most one more report the status stands still.
        std::thread::sleep(std::time::Duration::from_millis(50));
        let unread = worker.status.lock().unwrap().clone();
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(*worker.status.lock().unwrap(), unread, "no reader, no new summary");
        let seen = worker.status();
        while worker.status() == seen {
            std::thread::yield_now();
        }
        let finished = worker.finish().expect("the lab comes back");
        assert!(finished.lab.experiment().chronicle().generations() > 2, "it kept simulating");
    }

    #[test]
    fn a_long_history_is_summed_up_less_often() {
        assert_eq!(pace(0), 1, "at the start: after every generation");
        assert_eq!(pace(3_999), 1, "and for a good while");
        assert_eq!(pace(4_000), 2, "then every other one");
        assert_eq!(pace(1_000_000), 500, "a million generations: twice in a thousand");
    }

    #[test]
    fn stopping_returns_the_lab_at_a_generation_boundary_without_a_notice() {
        let worker = Worker::start(
            Lab::new(1, config()),
            Goal::Generations(u32::MAX),
            Takeover::Never,
            Locale::En,
        )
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
        let finished =
            run(Lab::new(1, config()), Goal::Generations(0), &Takeover::Never, &stop, |_, _| {});
        assert_eq!(finished.notice, Some(Notice::FastDone(0)), "nothing was simulated");
        let counted = Playback { left: Some(7), ..Playback::default() };
        assert_eq!(Goal::of(counted), Goal::Generations(7), "a typed number is the goal");
        assert_eq!(Goal::of(Playback::default()), Goal::Adapted, "otherwise: until all survive");
        stop.store(true, Ordering::Relaxed);
        let stopped = run(Lab::new(1, config()), Goal::Adapted, &Takeover::Never, &stop, |_, _| {});
        assert_eq!(stopped.notice, None, "a stop set before the start runs nothing");
        assert_eq!(stopped.lab.experiment().chronicle().generations(), 0, "no generation");
    }

    /// An experiment nobody survives: every generation is an extinction.
    fn doomed() -> Lab {
        Lab::new(1, ExperimentConfig { lifespan_seconds: 0, ..config() })
    }

    #[test]
    fn a_fast_forward_ends_at_the_extinction_the_game_asks_about() {
        let stop = AtomicBool::new(false);
        let unasked = run(doomed(), Goal::Generations(30), &Takeover::Never, &stop, |_, _| {});
        assert_eq!(unasked.notice, Some(Notice::FastDone(30)), "nothing to ask: it runs through");
        let asked = run(doomed(), Goal::Generations(30), &Takeover::Ask, &stop, |_, _| {});
        assert_eq!(asked.notice, None, "it ends without a word of its own");
        assert_eq!(asked.lab.experiment().chronicle().extinctions(), ASK_FROM, "at the tenth");
        assert!(asked.lab.died_out(), "with the extinction unanswered: the window asks");
    }

    #[test]
    fn a_fast_forward_lets_the_saved_evolies_take_over_without_asking() {
        let founders = Experiment::new(config()).genomes().to_vec();
        let always = Takeover::Always("Learnt".to_owned(), founders.clone());
        let stop = AtomicBool::new(false);
        let finished = run(doomed(), Goal::Generations(12), &always, &stop, |_, _| {});
        assert_eq!(finished.notice, Some(Notice::FastDone(12)), "it runs through");
        let taken: Vec<u32> =
            finished.lab.experiment().history().iter().map(|change| change.generation).collect();
        // Once they took over they are the founders: the later extinctions need no deed.
        assert_eq!(taken, [11], "after the tenth extinction, once");
        // What is born after the later extinctions are their children, mutated as always.
        let kept = finished.lab.experiment().founders().map(|chosen| chosen.evolies.clone());
        assert_eq!(kept, Some(founders), "and they stay the founders to the end");
    }
}
