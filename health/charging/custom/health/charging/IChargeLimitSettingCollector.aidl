/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.health.charging;

import custom.health.charging.ChargeLimit;

/** @hide */
oneway interface IChargeLimitSettingCollector {
    /** The charge limit set by the user, or null when there is none. */
    void emit(in @nullable ChargeLimit limit);
}
