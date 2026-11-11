// SPDX-FileCopyrightText: The halogenOS Project
// SPDX-License-Identifier: Apache-2.0

//! The charger of a device and the modes it is set to.

use log::error;

use crate::error::{describe, Error};

/// What the charger does with the power supplied by a plugged-in charger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChargeMode {
    /// The charger charges the battery.
    Charge,
    /// The charger powers the phone without charging the battery.
    Hold,
    /// The phone runs on battery while the charger is plugged in.
    Drain,
}

impl ChargeMode {
    /// Normal charging: the mode without a target and after the HAL stops.
    pub(crate) const NORMAL: Self = Self::Charge;
}

/// What the charger does after [`Charger::set`], as the system shows it to the user. It differs
/// from the mode passed to `set` where the charger of a device cannot follow that mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppliedMode {
    /// The charger charges the battery.
    Charge,
    /// The charger powers the phone without charging the battery.
    Hold,
    /// The phone runs on battery.
    Drain {
        /// Whether a cable or pad is connected. False where the device cannot read it.
        charger_present: bool,
    },
}

/// The charger followed `mode`. Drain counts the charger as not present, so a device that reads
/// whether one is connected builds `Drain` itself.
impl From<ChargeMode> for AppliedMode {
    fn from(mode: ChargeMode) -> Self {
        match mode {
            ChargeMode::Charge => Self::Charge,
            ChargeMode::Hold => Self::Hold,
            ChargeMode::Drain => Self::Drain { charger_present: false },
        }
    }
}

/// Why the library calls [`Charger::set`].
#[derive(Debug)]
pub enum SetReason {
    /// A new target, including the first one at the start of the HAL and normal charging when the
    /// HAL stops.
    Target,
    /// A uevent of the power supply with this name.
    PowerSupply(String),
    /// A power supply changed, but its name is unknown: the kernel dropped uevents while the socket
    /// was full, or a power supply uevent came without the name of the supply it came from.
    UnknownPowerSupply,
}

/// The charger of one device. The library calls `set` on each new target and each power supply
/// uevent, and with [`ChargeMode::Charge`] when the HAL stops.
pub trait Charger {
    /// Sets the charger to `mode`, for `reason`, and returns what the charger does then.
    ///
    /// # Errors
    ///
    /// The error from a driver attribute that could not be read or written. The library reports
    /// the mode as unknown until the next call succeeds. The next power supply uevent calls `set`
    /// again, with the reason from that uevent.
    fn set(&mut self, mode: ChargeMode, reason: &SetReason) -> Result<AppliedMode, Error>;
}

/// The charger of the device. Dropping it restores normal charging.
pub(crate) struct RestoringCharger<C: Charger>(C);

impl<C: Charger> RestoringCharger<C> {
    pub(crate) fn new(charger: C) -> Self {
        Self(charger)
    }
}

impl<C: Charger> Charger for RestoringCharger<C> {
    fn set(&mut self, mode: ChargeMode, reason: &SetReason) -> Result<AppliedMode, Error> {
        self.0.set(mode, reason)
    }
}

impl<C: Charger> Drop for RestoringCharger<C> {
    fn drop(&mut self) {
        if let Err(error) = self.set(ChargeMode::NORMAL, &SetReason::Target) {
            error!("Cannot return to normal charging: {}", describe(&error));
        }
    }
}
