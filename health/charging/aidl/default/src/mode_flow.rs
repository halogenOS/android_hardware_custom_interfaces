// SPDX-FileCopyrightText: The halogenOS Project
// SPDX-License-Identifier: Apache-2.0

//! The binder side of the flow of applied modes collected by the system. The latest mode applied
//! by the controller goes to the latest collector, at once and then on each change.

use binder::{BinderFeatures, Interface, StatusCode, Strong};
use custom_hardware_health_charging::aidl::custom::hardware::health::charging::{
    ChargeMode::ChargeMode,
    ChargeModeReport::ChargeModeReport,
    IChargeModeCollector::IChargeModeCollector,
    IChargeModeFlow::{BnChargeModeFlow, IChargeModeFlow},
};
use log::warn;
use tokio::sync::watch;

use crate::charger::AppliedMode;

/// The latest collector passed by the system. `None` before the first one.
type LatestCollector = Option<Strong<dyn IChargeModeCollector>>;

/// Emits the modes applied by the controller to the latest collector of the system.
pub(crate) struct ModeFlow {
    collectors: watch::Receiver<LatestCollector>,
    applied: watch::Receiver<Option<AppliedMode>>,
}

impl ModeFlow {
    /// Returns the flow, its binder for the system, and the sender for the applied modes. `None`
    /// means the mode is unknown.
    pub(crate) fn new() -> (Self, Strong<dyn IChargeModeFlow>, watch::Sender<Option<AppliedMode>>) {
        let (collectors, latest_collector) = watch::channel(None);
        let (applied, receiver) = watch::channel(None);
        let binder =
            BnChargeModeFlow::new_binder(Collectors(collectors), BinderFeatures::default());
        (Self { collectors: latest_collector, applied: receiver }, binder, applied)
    }

    /// Runs until both the binder and the controller are gone.
    pub(crate) async fn run(mut self) {
        let mut collector = None;
        loop {
            tokio::select! {
                Ok(()) = self.collectors.changed() => {
                    collector.clone_from(&self.collectors.borrow_and_update());
                }
                Ok(()) = self.applied.changed() => {}
                else => return,
            }
            let report = self.applied.borrow_and_update().map(ChargeModeReport::from);
            if let Some(current) = &collector {
                if let Err(status) = current.emit(report.as_ref()) {
                    warn!("Cannot emit the charge mode: {status}");
                    // A collector that died is dropped, and the system collects again after it
                    // restarts. After any other error, the next change goes to the same collector.
                    if status.transaction_error() == StatusCode::DEAD_OBJECT {
                        collector = None;
                    }
                }
            }
        }
    }
}

/// Passes the collectors of the system to [`ModeFlow`] from binder threads.
struct Collectors(watch::Sender<LatestCollector>);

impl Interface for Collectors {}

impl IChargeModeFlow for Collectors {
    fn collect(&self, collector: &Strong<dyn IChargeModeCollector>) -> binder::Result<()> {
        self.0.send_modify(|latest| *latest = Some(collector.clone()));
        Ok(())
    }
}

impl From<AppliedMode> for ChargeModeReport {
    fn from(applied: AppliedMode) -> Self {
        let (mode, charger_present) = match applied {
            AppliedMode::Charge => (ChargeMode::CHARGE, false),
            AppliedMode::Hold => (ChargeMode::HOLD, false),
            AppliedMode::Drain { charger_present } => (ChargeMode::DRAIN, charger_present),
        };
        Self { mode, chargerPresent: charger_present }
    }
}
