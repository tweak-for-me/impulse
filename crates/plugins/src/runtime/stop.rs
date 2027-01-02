//! Why a call ended without a reply, and whose doing it was.

use std::fmt;

use model::{Failure, FailureKind};
use wasmi::{TrapCode, errors::HostError};

/// Not a `std::error::Error`: `anyhow`'s own conversion would leave out the `Failure`.
#[derive(Clone, Debug)]
pub enum Stop {
    /// The guest's own doing: a trap, a limit, a reply that does not read.
    Fault(String),
    /// The guest's own doing too: it used up its time or its steps, and might still have answered.
    Spent(String),
    /// The caller's deadline, which a queue, the network or a busy PC used up.
    Late,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fault(what) | Self::Spent(what) => f.write_str(what),
            Self::Late => f.write_str("past the call's deadline"),
        }
    }
}

impl HostError for Stop {}

impl From<&wasmi::Error> for Stop {
    fn from(error: &wasmi::Error) -> Self {
        match error.downcast_ref::<Self>() {
            Some(stop) => stop.clone(),
            None if error.as_trap_code() == Some(TrapCode::GrowthOperationLimited) => {
                Self::Fault("past its limit of memory or table elements".into())
            }
            None => Self::Fault(format!("trapped: {error}")),
        }
    }
}

impl From<wasmi::Error> for Stop {
    fn from(error: wasmi::Error) -> Self {
        Self::from(&error)
    }
}

impl From<Stop> for anyhow::Error {
    fn from(stop: Stop) -> Self {
        let kind = match stop {
            Stop::Fault(_) => FailureKind::Refused,
            Stop::Spent(_) | Stop::Late => FailureKind::Offline,
        };
        Self::msg(stop).context(Failure::new(kind))
    }
}

/// Whether a call failed by the guest's own fault. The network, a deadline used up elsewhere and an error the guest
/// answered with are not. Ask before the error becomes a `Failure`, which keeps only its text.
pub fn fault(error: &anyhow::Error) -> bool {
    matches!(error.downcast_ref::<Stop>(), Some(Stop::Fault(_) | Stop::Spent(_)))
}
