package net.bet420.smsbridge.core

import java.io.File

/**
 * পাঠানো বাকি SMS, ফোনের নিজের ফোল্ডারে এনক্রিপ্ট করা ফাইলে। রিস্টার্ট বা অ্যাপ বন্ধ হলেও থাকে।
 * waiting/<সময়>_<id> = বাকি; done/<id> = খালি চিহ্ন (আবার ইনবক্স থেকে তোলা ঠেকাতে)।
 */
class EventQueue(dir: File, private val seal: (ByteArray) -> ByteArray, private val open: (ByteArray) -> ByteArray) {
    class Item(val id: String, val event: SmsEvent, internal val file: File)

    private val waiting = File(dir, "waiting").apply { mkdirs() }
    private val done = File(dir, "done").apply { mkdirs() }

    private fun files(): List<File> = waiting.listFiles { f -> !f.name.endsWith(".tmp") }.orEmpty().sortedBy { it.name }

    @Synchronized
    fun knows(id: String): Boolean = File(done, id).exists() || files().any { it.name.endsWith("_$id") }

    /** @return নতুন হলে true; আগেই থাকলে বা পাঠানো হয়ে গেলে কিছুই করে না */
    @Synchronized
    fun add(event: SmsEvent): Boolean {
        if (knows(event.id)) return false
        val target = File(waiting, "%013d_%s".format(event.receivedAt, event.id))
        val tmp = File(waiting, target.name + ".tmp")
        tmp.writeBytes(seal(Codec.encode(event)))
        check(tmp.renameTo(target)) { "জমা রাখা যায়নি" }
        return true
    }

    @Synchronized
    fun size(): Int = files().size

    /** পুরনো আগে। যে ফাইল আর খোলা যায় না (কী হারালে) সেটা মুছে যায়, বাকিগুলো আটকায় না। */
    @Synchronized
    fun pending(): List<Item> = files().mapNotNull { f ->
        try {
            val e = Codec.decode(open(f.readBytes()))
            Item(e.id, e, f)
        } catch (_: Exception) {
            f.delete()
            null
        }
    }

    @Synchronized
    fun finish(item: Item) {
        File(done, item.id).createNewFile()
        item.file.delete()
    }

    @Synchronized
    fun forgetDoneBefore(time: Long) {
        done.listFiles().orEmpty().filter { it.lastModified() < time }.forEach { it.delete() }
    }

    @Synchronized
    fun clear() {
        for (d in listOf(waiting, done)) d.listFiles()?.forEach { it.delete() }
    }
}

internal object Codec {
    fun encode(e: SmsEvent): ByteArray {
        val out = java.io.ByteArrayOutputStream()
        java.io.DataOutputStream(out).use { d ->
            d.writeByte(1)
            d.writeUTF(e.sender); d.writeUTF(e.body); d.writeLong(e.receivedAt); d.writeUTF(e.source.name)
            d.writeBoolean(e.sim != null)
            e.sim?.let { d.writeUTF(it.id); d.writeInt(it.slot); d.writeUTF(it.label) }
        }
        return out.toByteArray()
    }

    fun decode(bytes: ByteArray): SmsEvent = java.io.DataInputStream(bytes.inputStream()).use { d ->
        require(d.readByte().toInt() == 1)
        val sender = d.readUTF(); val body = d.readUTF(); val received = d.readLong(); val source = Source.valueOf(d.readUTF())
        val sim = if (d.readBoolean()) Sim(d.readUTF(), d.readInt(), d.readUTF()) else null
        SmsEvent(sender, body, received, sim, source)
    }
}
