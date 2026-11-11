// SPDX-FileCopyrightText: The halogenOS Project
// SPDX-License-Identifier: Apache-2.0

//! Applies the latest target to the battery each time the target or a power supply changes.

use std::{convert::Infallible, mem};

use log::error;
use tokio::sync::watch;

use crate::{
    band::Band,
    battery::BatteryLevel,
    charger::{AppliedMode, ChargeMode, Charger, SetReason},
    error::{describe, ServiceError},
    power_supply::PowerSupplyEvents,
};

/// Sets the charger from the target and the battery level, and publishes what the charger does.
pub(crate) struct Controller<C> {
    charger: C,
    /// The latest target. `None` means normal charging.
    targets: watch::Receiver<Option<Band>>,
    /// The mode set last affects whether a battery inside the band charges or rests.
    mode: ChargeMode,
    /// What the charger does after the last call. `None` means unknown.
    applied: watch::Sender<Option<AppliedMode>>,
}

impl<C: Charger> Controller<C> {
    pub(crate) fn new(
        charger: C,
        targets: watch::Receiver<Option<Band>>,
        applied: watch::Sender<Option<AppliedMode>>,
    ) -> Self {
        Self { charger, targets, mode: ChargeMode::NORMAL, applied }
    }

    /// Runs until the uevents stop.
    pub(crate) async fn run(
        mut self,
        power_supply: PowerSupplyEvents,
    ) -> Result<Infallible, ServiceError> {
        let mut reason = SetReason::Target;
        loop {
            self.apply(&reason);
            reason = tokio::select! {
                Ok(()) = self.targets.changed() => SetReason::Target,
                changed = power_supply.changed() => changed?,
            };
        }
    }

    fn apply(&mut self, reason: &SetReason) {
        let target = *self.targets.borrow_and_update();
        let mode = target.map_or(ChargeMode::NORMAL, |target| {
            BatteryLevel::read().map_or_else(
                |error| {
                    // Hold neither drains the battery nor charges it past the target.
                    error!("Cannot read the battery level, using Hold: {}", describe(&error));
                    ChargeMode::Hold
                },
                |level| target.mode_at(level, self.mode),
            )
        });
        self.mode = mode;
        let applied = self
            .charger
            .set(mode, reason)
            .inspect_err(|error| {
                // The next power supply uevent calls `apply` again.
                error!("Cannot set the charger to {mode:?}: {}", describe(error));
            })
            .ok();
        // Power supply uevents come far more often than the charger changes, so only a change
        // notifies the system.
        let _notified =
            self.applied.send_if_modified(|latest| mem::replace(latest, applied) != applied);
    }
}
