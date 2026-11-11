/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.hardware.health.charging;

/** What the charger does with the power supplied by a plugged-in charger. */
@VintfStability
@Backing(type="int")
enum ChargeMode {
    /** The charger charges the battery. */
    CHARGE,
    /** The charger powers the phone without charging the battery. */
    HOLD,
    /** The phone runs on battery. */
    DRAIN,
}
