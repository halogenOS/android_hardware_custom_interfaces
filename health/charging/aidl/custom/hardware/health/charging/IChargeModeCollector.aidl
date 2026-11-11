/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.hardware.health.charging;

import custom.hardware.health.charging.ChargeModeReport;

/** Receives the modes of a flow. Only the latest mode counts. */
@VintfStability
oneway interface IChargeModeCollector {
    /**
     * The report contains the mode the charger is in. A null report means the HAL does not know
     * the mode, because it has not set the charger yet or setting it failed.
     */
    void emit(in @nullable ChargeModeReport report);
}
