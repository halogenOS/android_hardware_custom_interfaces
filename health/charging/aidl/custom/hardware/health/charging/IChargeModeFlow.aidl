/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.hardware.health.charging;

import custom.hardware.health.charging.IChargeModeCollector;

/** The modes the HAL sets the charger to, published to the system. */
@VintfStability
interface IChargeModeFlow {
    /**
     * Emits the current mode to the collector first, then every change. Each call replaces the
     * collector of the call before.
     */
    oneway void collect(IChargeModeCollector collector);
}
