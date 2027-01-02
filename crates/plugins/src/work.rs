//! Admission happens before blocking work. The permit stays with the worker even if its caller goes away.

use std::{sync::Arc, time::Instant};

use async_lock::{Semaphore, SemaphoreGuardArc};
use blocking::unblock;
use futures::{FutureExt, future::BoxFuture};
use model::{
    Failure, FailureKind,
    extensions::{Slot, Told},
};
use sdk::wire;

use crate::{
    Inner, contributions, mistakes,
    runtime::{self, Budget, Net},
};

pub struct Load {
    rule: Arc<Semaphore>,
    interactive: Arc<Semaphore>,
    source: Arc<Semaphore>,
    maps: Arc<Semaphore>,
    background: Arc<Semaphore>,
}

impl Default for Load {
    fn default() -> Self {
        let slots = |n| Arc::new(Semaphore::new(n));
        Self { rule: slots(1), interactive: slots(2), source: slots(3), maps: slots(4), background: slots(1) }
    }
}

struct Permit {
    _local: SemaphoreGuardArc,
    _global: async_lock::SemaphoreGuard<'static>,
}

impl Load {
    async fn admit(&self, budget: Budget) -> Option<Permit> {
        static RULE: Semaphore = Semaphore::new(1);
        static INTERACTIVE: Semaphore = Semaphore::new(4);
        static SOURCE: Semaphore = Semaphore::new(4);
        static MAPS: Semaphore = Semaphore::new(8);
        static BACKGROUND: Semaphore = Semaphore::new(2);
        static QUEUE: Semaphore = Semaphore::new(128);
        let (local, global) = match budget {
            Budget::Rule => return Some(Permit { _local: self.rule.try_acquire_arc()?, _global: RULE.try_acquire()? }),
            Budget::Interactive => (&self.interactive, &INTERACTIVE),
            Budget::Maps => (&self.maps, &MAPS),
            Budget::Source => (&self.source, &SOURCE),
            Budget::Background => (&self.background, &BACKGROUND),
        };
        let _queued = QUEUE.try_acquire()?;
        Some(Permit { _local: local.acquire_arc().await, _global: global.acquire().await })
    }
}

#[derive(Clone)]
pub struct Call {
    pub budget: Budget,
    pub deadline: runtime::Deadline,
}

impl Call {
    pub fn check(&self) -> Result<(), Failure> {
        if self.deadline.cancelled() || Instant::now() >= self.deadline.at {
            return Err(Failure::new(FailureKind::Offline));
        }
        Ok(())
    }

    pub fn net(&self, net: Net) -> Net {
        let call = self.clone();
        Arc::new(move |url, limit, left| {
            call.check().map_err(|_| wire::Error::new(wire::ErrorKind::Offline, "cancelled"))?;
            net(url, limit, left)
        })
    }
}

#[derive(Default)]
pub struct Health {
    pub failure: Option<Failure>,
    faults: u8,
}

impl Inner {
    pub fn task<T: Send + 'static>(
        self: &Arc<Self>,
        budget: Budget,
        deadline: Instant,
        run: impl FnOnce(&Self, &Call) -> anyhow::Result<T> + Send + 'static,
    ) -> BoxFuture<'static, Result<T, Failure>> {
        let slot = if budget == Budget::Rule { Slot::Autofind } else { Slot::Tables };
        let item = self.items.iter().find(|item| item.slot == slot && budget != Budget::Maps);
        let part = item.map_or_else(|| contributions::MAPS.to_owned(), |item| item.id.clone());
        self.task_of(part, budget, deadline, run)
    }

    /// [`Self::task`] of the part `part`, which its faults name.
    pub fn task_of<T: Send + 'static>(
        self: &Arc<Self>,
        part: String,
        budget: Budget,
        deadline: Instant,
        run: impl FnOnce(&Self, &Call) -> anyhow::Result<T> + Send + 'static,
    ) -> BoxFuture<'static, Result<T, Failure>> {
        let inner = self.clone();
        async move {
            let permit = {
                let admit = inner.load.admit(budget);
                let expired = async {
                    async_io::Timer::at(deadline).await;
                    None
                };
                futures::pin_mut!(admit, expired);
                futures::future::select(admit, expired).await.factor_first().0.ok_or_else(|| Failure::new(FailureKind::Offline))?
            };
            let caller = Arc::new(());
            let call = Call { budget, deadline: runtime::Deadline::until(deadline, &caller, inner.life.clone()) };
            unblock(move || {
                let _permit = permit;
                call.check()?;
                let started = Instant::now();
                let result = run(&inner, &call);
                let took = started.elapsed();
                let mut health = inner.health.lock();
                if call.deadline.cancelled() {
                    return Err(Failure::new(FailureKind::Refused));
                }
                match result {
                    Ok(value) => {
                        call.check()?;
                        *health = Health::default();
                        drop(health);
                        let drawn = matches!(budget, Budget::Interactive).then(|| (took, budget.limits().share));
                        inner.life.tell(Told::Ran { part, drawn });
                        Ok(value)
                    }
                    Err(error) => {
                        let fault = (runtime::fault(&error) || error.is::<InvalidReply>()).then(|| {
                            let file = inner.manifest.module.as_deref().unwrap_or_default();
                            mistakes::thrown(file, inner.runtime.text(), &error.root_cause().to_string())
                        });
                        health.faults += u8::from(fault.is_some());
                        let stop = health.faults >= model::extensions::FAULTS;
                        let failure = Failure::from(error);
                        // One that repeats on every press or tick is told once.
                        if health.failure.as_ref().is_none_or(|last| last.detail != failure.detail) {
                            log::warn!("{}: {failure}", inner.scope.source.as_str());
                        }
                        health.failure = Some(failure.clone());
                        drop(health);
                        if let Some(mistake) = fault {
                            inner.life.tell(Told::Fault { part, mistake });
                        }
                        if stop {
                            inner.life.stop();
                        }
                        Err(failure)
                    }
                }
            })
            .await
        }
        .boxed()
    }
}

#[derive(Debug)]
struct InvalidReply(String);

impl std::fmt::Display for InvalidReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid answer: {}", self.0)
    }
}

pub fn invalid(why: anyhow::Error) -> anyhow::Error {
    crate::refused(anyhow::Error::msg(InvalidReply(runtime::line(format!("{why:#}").as_bytes()).into_owned())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;

    #[test]
    fn heavy_work_never_reserves_a_decision_slot_and_a_busy_rule_does_not_queue() {
        let load = Load::default();
        let _job = block_on(load.admit(Budget::Background)).unwrap();
        assert!(load.admit(Budget::Background).now_or_never().is_none());
        let _rule = load.rule.try_acquire().unwrap();
        assert!(block_on(load.admit(Budget::Rule)).is_none());
        assert!(block_on(load.admit(Budget::Interactive)).is_some());
    }
}
