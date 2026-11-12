/*
 * SPDX-FileCopyrightText: The halogenOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package custom.health.charging;

import custom.health.charging.IChargeLimitStateCollector;

/** @hide */
interface IChargeLimitStateFlow {
    /**
     * Emits the current charge limit state to collector first, then every change. The flow stops
     * for collector when cancel is called with collector, or when the process holding collector
     * dies.
     */
    oneway void collect(IChargeLimitStateCollector collector);

    /** Stops emitting to collector. */
    oneway void cancel(IChargeLimitStateCollector collector);
}
