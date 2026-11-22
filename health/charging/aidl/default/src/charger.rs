// SPDX-FileCopyrightText: The halogenOS Project
// SPDX-License-Identifier: Apache-2.0

//! The charger of a device and the modes it is set to.

use std::{
    ops::{Deref, DerefMut},
    time::Duration,
};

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
    /// A uevent of a power supply.
    PowerSupply(PowerSupplyUevent),
    /// A power supply changed, but its name is unknown: the kernel dropped uevents while the socket
    /// was full, or a power supply uevent came without the name of the supply it came from.
    UnknownPowerSupply,
    /// The charger asked through [`Charger::interval_to_set_again`] to be set again, and that
    /// interval has passed.
    AskedToSetAgain,
}

/// A uevent of one power supply.
#[derive(Debug)]
pub struct PowerSupplyUevent {
    /// The name of the supply, which is also its directory in `/sys/class/power_supply`.
    pub name: String,
    /// Whether the uevent reports the supply online. `None` for a uevent without the online
    /// property, which the kernel leaves out for a supply that does not have it or whose driver
    /// could not read it.
    pub online: Option<OnlineReport>,
}

/// Whether a power supply uevent reports its supply online.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnlineReport {
    /// The supply is online.
    Online,
    /// The supply is offline.
    Offline,
    /// The online property holds text that is not a number.
    Unknown,
}

/// The charger of one device. The library calls `set` on each new target, each power supply
/// uevent and each interval returned by `interval_to_set_again`, and with [`ChargeMode::Charge`]
/// when the HAL stops.
pub trait Charger {
    /// Sets the charger to `mode`, for `reason`, and returns what the charger does then.
    ///
    /// # Errors
    ///
    /// The error from a driver attribute that could not be read or written. The library reports
    /// the mode as unknown until the next call succeeds. The next power supply uevent calls `set`
    /// again, with the reason from that uevent, and so does the interval that the last call that
    /// succeeded asked for.
    fn set(&mut self, mode: ChargeMode, reason: &SetReason) -> Result<AppliedMode, Error>;

    /// How often the library calls `set` again, with [`SetReason::AskedToSetAgain`], while the
    /// charger does `applied`. It is for a change that no power supply uevent reports. The default
    /// asks for no calls beyond the targets and uevents.
    ///
    /// The library calls this after each call of `set` that succeeds. It uses one interval until
    /// the returned interval changes, also across calls of `set` for other reasons and calls that
    /// fail.
    fn interval_to_set_again(&self, _applied: AppliedMode) -> Option<Duration> {
        None
    }
}

/// The charger of the device. Dropping it restores normal charging.
pub(crate) struct RestoringCharger<C: Charger>(C);

impl<C: Charger> RestoringCharger<C> {
    pub(crate) fn new(charger: C) -> Self {
        Self(charger)
    }
}

impl<C: Charger> Deref for RestoringCharger<C> {
    type Target = C;

    fn deref(&self) -> &C {
        &self.0
    }
}

impl<C: Charger> DerefMut for RestoringCharger<C> {
    fn deref_mut(&mut self) -> &mut C {
        &mut self.0
    }
}

impl<C: Charger> Drop for RestoringCharger<C> {
    fn drop(&mut self) {
        if let Err(error) = self.0.set(ChargeMode::NORMAL, &SetReason::Target) {
            error!("Cannot return to normal charging: {}", describe(&error));
        }
    }
}
