/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.health.charging;

/** @hide */
@Backing(type="int")
enum ChargeLimitMode {
    /** The charger charges the battery. */
    CHARGE,
    /** The charger powers the phone without charging the battery. */
    HOLD,
    /** The phone runs on battery. */
    DRAIN,
}
