package np.com.jagdishsah.luna.play

import java.net.URI
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.format.ResolverStyle
import java.util.Locale

data class Companion(val id:String,val name:String,val description:String,val snack:String,val greeting:String,val study:String)
val companions=listOf(
    Companion("luna","Luna","Curious Himalayan fox","Berry","Let's find something bright.","One question at a time."),
    Companion("pipal","Pipal","Playful red panda","Momo","Momo patrol reporting for duty!","Race me through three questions."),
    Companion("tara","Tara","Patient moon rabbit","Carrot","A quiet moment under the moon.","Close your notes. Explain one idea."),
    Companion("kalo","Kalo","Dry-witted midnight cat","Fish","I was keeping your seat warm.","Your notes won't read themselves."),
    Companion("alya","Alya","Silver-haired, blue-eyed anime-inspired companion","Tea","Доброе утро! A little courage today.","Не сдавайся! One more problem."),
    Companion("mahiru","Mahiru","Golden-haired, gentle anime-inspired companion","Cake","Welcome back. Have you eaten?","Let's take it one careful step at a time.")
)
fun companion(id:String?)=companions.firstOrNull{it.id==id}?:companions.first()
fun ownerName(raw:String?)=raw.orEmpty().filterNot{it.isISOControl()}.trim().split(Regex("\\s+")).joinToString(" ").take(32).ifBlank{"friend"}
fun validBirthday(s:String):Boolean = s.isBlank() || (Regex("[0-9]{2}-[0-9]{2}").matches(s) && runCatching{LocalDate.parse("2000-$s",DateTimeFormatter.ISO_LOCAL_DATE.withResolverStyle(ResolverStyle.STRICT))}.isSuccess)
data class Bond(val pats:Int=0,val snacks:Int=0,val finds:Int=0,val study:Int=0,val chats:Int=0,val last:Long=0L,val energy:Int=78,val joy:Int=68,val curiosity:Int=60,val boredom:Int=10){
    val friendship get()=(pats.coerceAtMost(12)+snacks.coerceAtMost(8)+finds.coerceAtMost(20)+study.coerceAtMost(20)*3+chats.coerceAtMost(10)).coerceIn(0,100)
    val mood get()=when{energy<22->"Sleepy";boredom>68->"Restless";joy>85->"Delighted";curiosity>65->"Curious";joy<35->"Quiet";else->"Content"}
    fun event(kind:String,now:Long):Bond {fun inc(n:Int)=if(n==Int.MAX_VALUE)n else n+1
        val updated=when(kind){"pat"->copy(pats=inc(pats),last=now);"snack"->copy(snacks=inc(snacks),last=now);"find"->copy(finds=inc(finds),last=now);"study"->copy(study=inc(study),last=now);"chat"->copy(chats=inc(chats),last=now);"rest","idle"->this;else->return this}
        val delta=when(kind){"pat"->intArrayOf(0,4,1,-6);"snack"->intArrayOf(9,4,0,-4);"find"->intArrayOf(-1,3,8,-8);"study"->intArrayOf(-5,12,9,-14);"chat"->intArrayOf(0,4,3,-8);"rest"->intArrayOf(4,1,1,-1);else->intArrayOf(1,-1,-1,2)}
        return updated.copy(energy=(energy+delta[0]).coerceIn(0,100),joy=(joy+delta[1]).coerceIn(0,100),curiosity=(curiosity+delta[2]).coerceIn(0,100),boredom=(boredom+delta[3]).coerceIn(0,100))}
}
fun localReply(c:Companion,name:String,text:String,bond:Bond):String{
    val q=text.lowercase(Locale.ROOT)
    return when{
        listOf("study","focus","exam","homework").any{it in q}->c.study
        listOf("mood","how are","friendship").any{it in q}->"I'm feeling ${bond.mood.lowercase(Locale.ROOT)}. Friendship ${bond.friendship}/100."
        listOf("tired","stress","sad","lonely").any{it in q}->"Take a breath, $name. A small rest is allowed."
        listOf("eat","snack","hungry").any{it in q}->"${c.snack}, please!"
        else->"${c.greeting} Hello, $name."
    }
}
data class ChatProvider(val label:String,val endpoint:String,val anthropic:Boolean=false,val openAi:Boolean=false)
val chatProviders=listOf(
    ChatProvider("Offline",""),
    ChatProvider("OpenAI","https://api.openai.com/v1/chat/completions",openAi=true),
    ChatProvider("Gemini","https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"),
    ChatProvider("Anthropic","https://api.anthropic.com/v1/messages",anthropic=true),
    ChatProvider("Custom HTTPS · OpenAI compatible","")
)
fun safeEndpoint(raw:String):URI {
    require(raw.length<=512 && raw.all{it.code in 33..126} && '\\' !in raw)
    val u=URI(raw)
    require(u.scheme=="https" && !u.host.isNullOrBlank() && u.userInfo==null && u.rawQuery==null && u.rawFragment==null &&
      u.rawPath?.startsWith("/") == true && u.rawPath.length>1 && (u.port==-1 || u.port in 1..65535))
    return u
}
fun validChatKey(key:String)=key.isNotEmpty()&&key.length<=4096&&key.all{it.code in 33..126}
