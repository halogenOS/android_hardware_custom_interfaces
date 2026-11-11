/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.hardware.health.charging;

import custom.hardware.health.charging.ChargeMode;

/** The mode the HAL set the charger to. */
@VintfStability
parcelable ChargeModeReport {
    ChargeMode mode = ChargeMode.CHARGE;

    /**
     * In DRAIN, whether a cable or pad is connected. False in the other modes, and where the
     * device cannot read it.
     */
    boolean chargerPresent;
}
