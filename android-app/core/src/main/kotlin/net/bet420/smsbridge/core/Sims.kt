package net.bet420.smsbridge.core

/** id = Android-এর subscriptionId। একই SIM-এ একই থাকে, অন্য SIM ঢোকালে বদলায়; তাই SIM বদল ধরা যায়। */
data class Sim(val id: String, val slot: Int, val label: String)

object Sims {
    /** SMS কোন SIM-এ এসেছে। নিশ্চিত না হলে null: আন্দাজ করা হয় না, সার্ভার তখন অটো করে না। */
    fun resolve(subscriptionId: Int?, active: List<Sim>): Sim? =
        if (subscriptionId == null || subscriptionId < 0) null else active.singleOrNull { it.id == subscriptionId.toString() }
}
