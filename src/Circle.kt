package np.com.jagdishsah.luna.play

import android.content.Context
import android.content.SharedPreferences
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter

fun Context.character()=lookupCompanion(prefs().getString("companion-v2","luna"))
fun Context.owner()=ownerName(prefs().getString("owner-v2","Jagdish"))
fun Context.birthday()=prefs().getString("birthday-v2","").orEmpty()
fun Context.greeting():String=if(birthday().isNotBlank() && LocalDate.now().format(DateTimeFormatter.ofPattern("MM-dd"))==birthday())"Happy birthday, ${owner()}!" else "Hello, ${owner()}"
private fun SharedPreferences.bond(id:String):Bond{val k="v2-$id-";return Bond(getInt(k+"pats",0),getInt(k+"snacks",0),getInt(k+"finds",0),getInt(k+"study",0),getInt(k+"chats",0),getLong(k+"last",0),getInt(k+"energy",78),getInt(k+"joy",68),getInt(k+"curiosity",60),getInt(k+"boredom",10))}
fun Context.bond(id:String=character().id)=prefs().bond(journalId(id))
private val journalLock=Any()
fun Context.record(kind:String,id:String=character().id,studyHour:Int?=null,clearFocus:Boolean=false){
    synchronized(journalLock){
        val p=prefs();val who=journalId(id);val k="v2-$who-";val b=p.bond(who).event(kind,System.currentTimeMillis())
        val e=p.edit().putInt(k+"pats",b.pats).putInt(k+"snacks",b.snacks).putInt(k+"finds",b.finds).putInt(k+"study",b.study).putInt(k+"chats",b.chats).putLong(k+"last",b.last).putInt(k+"energy",b.energy).putInt(k+"joy",b.joy).putInt(k+"curiosity",b.curiosity).putInt(k+"boredom",b.boredom)
        if(kind=="study"&&studyHour!=null&&studyHour in 0..23){val key=k+"hour-$studyHour";e.putInt(key,(p.getInt(key,0).coerceAtMost(Int.MAX_VALUE-1)+1))}
        if(clearFocus)e.remove("focus").remove("focus-v2-who").remove("focus-v2-hour")
        e.apply()
    }
}
fun Context.habit(id:String=character().id):String{
    val p=prefs();val counts=(0..23).map{p.getInt("v2-${journalId(id)}-hour-$it",0)}
    val best=counts.maxOrNull()?:0
    return if(best<2)"Learning your study hours" else "Usual study hour: %02d:00".format(counts.indexOf(best))
}
fun Context.startFocus(){
    prefs().edit().putLong("focus",System.currentTimeMillis()+1500000)
        .putString("focus-v2-who",character().id).putInt("focus-v2-hour",LocalDateTime.now().hour).apply()
}
