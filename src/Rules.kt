package np.com.jagdishsah.luna.play
val quotes=listOf("One honest attempt is worth a page of copied answers.","Give the hardest line of your notes five quiet minutes.","Your next working program begins with a blank file.","A rough diagram can unlock a difficult proof.","Make one mistake on paper today and learn its shape.","Curiosity starts with a question you can write down.","Practice is a promise you keep in small pieces.","Understanding begins where memorizing runs out.","Big projects are built one small test at a time.","A patient hour now buys a calmer exam morning.","The best hint is often hiding in the question.","Every bug you explain becomes a tool you keep.","Start with what you know. Build one step beyond it.","Even Machhapuchhre comes into view one ridge at a time.","Let a small success make the next step easier.","The first draft only has to give you a place to start.","A question asked today can save a week of guessing.","Every circuit begins with a single connection.","Slow progress still changes what you can do tomorrow.","Your future self will thank you for one clear example.","Take the chapter one idea at a time.","Confidence grows when you solve a problem unaided.","An unfinished exercise is an invitation to try again.","A small habit can carry you through a long semester.")
val tasks=listOf("Try one past question.","Explain one concept aloud.","Sketch the idea from memory.","Write a tiny example.","Review yesterday’s hardest step.","Close your notes and test yourself.","Find one gap in your understanding.","Work through one problem by hand.","Predict the answer before checking it.","Make a three-line summary.")
fun quote(i:Int)=quotes[i%24]+"\n"+tasks[(i%24+i/24)%10]
fun minute(t:Long)=((t/60000+345)%1440).toInt()
fun night(m:Int)=m>=1350||m<360
fun day(t:Long)=(t-900000)/86400000
fun movieApp(p:String)=listOf("org.videolan.vlc","com.mxtech.videoplayer.","is.xyz.mpv","app.mpvkt","com.google.android.videos","com.netflix.","com.amazon.avod","com.disney.","com.brave.browser","com.google.android.youtube","com.miui.videoplayer","com.samsung.android.video","com.brouken.player").any{p.startsWith(it)}
fun social(p:String)=p in listOf("com.instagram.android","com.instagram.lite","com.facebook.katana","com.facebook.lite","com.google.android.youtube","com.zhiliaoapp.musically","com.twitter.android","com.reddit.frontpage")
enum class Kind(val secs:Int){WATER(8),STUDY(10),BED(8),MOVIE(30),FOCUS(10),SCROLL(15)}
class Clock(var block:Long=0,var movie:Long=0){
 var slot=-1L
 var scrolling=0L
 fun step(t:Long,dt:Long,view:Boolean,feed:Boolean):List<Kind>{
 val out=mutableListOf<Kind>()
 val prev=block
 block=(block+dt)%3600000
 if(block<prev)out.add(Kind.STUDY) else if(prev<1800000&&block>=1800000)out.add(Kind.WATER)
 val s=(t+20700000)/600000
 if(s!=slot&&night(minute(t))&&(slot>=0||minute(t)%10==0))out.add(Kind.BED)
 slot=s
 if(view)movie+=dt
 if(movie>=7200000){movie%=7200000;out.add(Kind.MOVIE)}
 scrolling=if(feed)scrolling+dt else 0
 if(scrolling>=1800000){scrolling=0;out.add(Kind.SCROLL)}
 return out
 }
}

class Streak {
 var last=0L
 var app=""
 var total=0L
 fun reset(){last=0;app="";total=0}
 fun advance(time:Long,next:String):Boolean{
   if(time<last)return false
   if(social(app))total+=time-last
   val fire=total>=1800000
   if(fire)total%=1800000
   if(!social(next))total=0
   last=time;app=next
   return fire
 }
}

// Normalized map cells keep targets valid after rotation or resizing.
data class Point(val x:Int,val y:Int)
class Trail(private val rng:kotlin.random.Random = kotlin.random.Random.Default) {
    private var cell = -1
    fun choose(w:Int,h:Int):Point {
        val cx=if(cell<0)rng.nextInt(3) else (cell%3+rng.nextInt(1,3))%3
        val cy=if(cell<0)rng.nextInt(3) else (cell/3+rng.nextInt(1,3))%3
        cell=cy*3+cx
        return Point(w.coerceAtLeast(0)*(cx*100+rng.nextInt(100))/300,
                     h.coerceAtLeast(0)*(cy*100+rng.nextInt(100))/300)
    }
}
fun toward(x:Int,y:Int,target:Point,pace:Int):Point{
    val dx=target.x-x
    val dy=target.y-y
    val distance=kotlin.math.hypot(dx.toDouble(),dy.toDouble())
    if(distance<=pace)return target
    val k=pace.coerceAtLeast(1)/distance
    return Point(x+Math.round(dx*k).toInt(),y+Math.round(dy*k).toInt())
}
fun gazePose(dx:Float,dy:Float):Int =
    72+((Math.round(kotlin.math.atan2(dx.toDouble(),-dy.toDouble())*8/Math.PI).toInt()+16)%16)
fun napAt(now:Long,idle:Long,low:Boolean,walk:Boolean)=
    low || (night(minute(now))&&idle>5000) || (!walk&&idle>90000)

// Nepal uses UTC+05:45 throughout this table's range.
fun nepalDay(now: Long) = Math.floorDiv(now + 345L * 60000, 86400000L)

// Month lengths from github.com/amitgaru/nepali-datetime (calendar_bs.csv).
// 2084 follows ionepal.com/en/convert. Recheck future years when published.
private val bsMonths = arrayOf(
    intArrayOf(31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30), // 2082
    intArrayOf(31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30), // 2083
    intArrayOf(31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31), // 2084
    intArrayOf(31, 32, 31, 32, 30, 31, 30, 30, 29, 30, 30, 30), // 2085
    intArrayOf(30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30), // 2086
    intArrayOf(31, 31, 32, 31, 31, 31, 30, 29, 30, 30, 30, 30), // 2087
    intArrayOf(30, 31, 32, 32, 30, 31, 30, 30, 29, 30, 30, 30), // 2088
    intArrayOf(30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30), // 2089
    intArrayOf(30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30), // 2090
    intArrayOf(31, 31, 32, 31, 31, 31, 30, 30, 29, 30, 30, 30), // 2091
    intArrayOf(30, 31, 32, 32, 31, 30, 30, 30, 29, 30, 30, 30), // 2092
    intArrayOf(30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30), // 2093
    intArrayOf(31, 31, 32, 31, 31, 30, 30, 30, 29, 30, 30, 30), // 2094
    intArrayOf(31, 31, 32, 31, 31, 31, 30, 29, 30, 30, 30, 30), // 2095
    intArrayOf(30, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30), // 2096
    intArrayOf(31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30), // 2097
    intArrayOf(31, 31, 32, 31, 31, 31, 29, 30, 29, 30, 29, 31), // 2098
    intArrayOf(31, 31, 32, 31, 31, 31, 30, 29, 29, 30, 30, 30), // 2099
    intArrayOf(31, 32, 31, 32, 30, 31, 30, 29, 30, 29, 30, 30), // 2100
)
private val monthNames = "Baisakh Jestha Asar Shrawan Bhadra Asoj Kartik Mangsir Poush Magh Falgun Chaitra".split(" ")

fun bsDate(day: Long): String? {
    var offset = day - java.time.LocalDate.of(2025, 4, 14).toEpochDay()
    if (offset < 0) return null
    for ((year, months) in bsMonths.withIndex()) {
        for ((month, length) in months.withIndex()) {
            if (offset < length) return "${offset + 1} ${monthNames[month]} ${2082 + year} BS"
            offset -= length
        }
    }
    return null
}

fun skyPhase(now: Long): Int = when (Math.floorMod(now / 60000L + 345L, 1440L) / 60L) {
    in 5L..11L -> 0
    in 12L..16L -> 1
    in 17L..19L -> 2
    else -> 3
}

fun nextSkyChange(now: Long): Long {
    val midnight = nepalDay(now) * 86400000L - 345L * 60000L
    return listOf(5, 12, 17, 20, 24).map { midnight + it * 3600000L }.first { it > now }
}
