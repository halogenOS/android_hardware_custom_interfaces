/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.health.charging;

import custom.health.charging.ChargeLimitState;

/** @hide */
oneway interface IChargeLimitStateCollector {
    /**
     * The charge limit is in state. A null state means the state is unknown. That covers a device
     * without a charge limit HAL that reports modes, a HAL that is not running, and a HAL that
     * failed to set the charger.
     */
    void emit(in @nullable ChargeLimitState state);
}
