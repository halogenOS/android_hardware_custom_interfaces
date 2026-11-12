/*
 * Copyright (C) 2026 The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.health.charging;

import custom.health.charging.ChargeLimit;
import custom.health.charging.IChargeLimitSettingFlow;
import custom.health.charging.IChargeLimitStateFlow;

/** @hide */
interface IChargingControlManager {
    boolean isSupported();

    /**
     * Stores limit, or removes the charge limit when limit is null. Returns
     * false when the band of limit lies outside the levels a charge limit
     * allows, or when storing it failed. The caller needs the
     * WRITE_SECURE_SETTINGS permission.
     */
    boolean setLimit(in @nullable ChargeLimit limit);

    /** The flow that emits the charge limit set by the user. */
    IChargeLimitSettingFlow getLimitSettingFlow();

    /** The flow that emits the charge limit state. */
    IChargeLimitStateFlow getLimitStateFlow();
}
