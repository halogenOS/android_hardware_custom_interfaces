/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.health.charging;

import custom.health.charging.ChargeLimitMode;

/** @hide */
parcelable ChargeLimitState {
    /** What the charge limit set the charger to. */
    ChargeLimitMode mode = ChargeLimitMode.CHARGE;

    /**
     * In DRAIN, whether a cable or pad is connected. False in the other modes, and where the
     * device cannot read it.
     */
    boolean chargerPresent;
}
