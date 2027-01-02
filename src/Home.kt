package np.com.jagdishsah.luna.play
import android.app.*
import android.content.*
import android.graphics.*
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.*
import android.provider.Settings
import android.view.*
import android.widget.*

fun Context.prefs()=getSharedPreferences("luna",0)
fun Context.dp(n:Int)=(n*resources.displayMetrics.density).toInt()
fun color(s:String)=Color.parseColor("#"+s)
fun Context.round(s:String)=GradientDrawable().apply{setColor(color(s));cornerRadius=dp(22).toFloat()}
fun Context.access()=getSystemService(AppOpsManager::class.java)!!.checkOpNoThrow("android:get_usage_stats",applicationInfo.uid,packageName)==AppOpsManager.MODE_ALLOWED
fun Context.launch(action:String="start"){
 try{startForegroundService(Intent(this,Fox::class.java).setAction(action))}
 catch(_:Exception){Toast.makeText(this,"Open Luna to restart your fox.",Toast.LENGTH_LONG).show()}
}
class Boot:BroadcastReceiver(){
 override fun onReceive(c:Context,i:Intent){
 if (i.action == "luna.RESTORE") {
    if (!c.keepCard()) return
    // Let Android finish removing the old card before reusing its ID.
    val pending = goAsync()
    Handler(Looper.getMainLooper()).postDelayed({
        try {
            if (c.keepCard()) c.syncCard()
        } finally {
            pending.finish()
        }
    }, 650L)
    return
 }
 if(i.action=="luna.COMPACT" || i.action=="luna.SCENE")
    c.prefs().edit().putBoolean("scene",i.action=="luna.SCENE").apply()
 c.syncCard()
 if(i.action==Intent.ACTION_BOOT_COMPLETED&&c.prefs().getBoolean("boot",false)&&Settings.canDrawOverlays(c))c.launch()
 }
}
object Art{
 private var bitmap:Bitmap?=null
 fun get(c:Context):Bitmap=bitmap?:c.assets.open("luna.png").use{BitmapFactory.decodeStream(it,null,BitmapFactory.Options().apply{inSampleSize=2})!!}.also{bitmap=it}
}
class Sprite(c:Context):View(c){
 var bite=""
 var angry=false
 val letters=Paint(Paint.ANTI_ALIAS_FLAG).apply{textAlign=Paint.Align.CENTER;isFakeBoldText=true}
 val img=Art.get(c)
 val ink=Paint(Paint.FILTER_BITMAP_FLAG)
 val src=Rect();val dst=Rect()
 var pose=0
 set(v){if(field!=v){field=v;invalidate()}}
 override fun onDraw(canvas:Canvas){
 val x=pose%8*96;val y=pose/8*104
 src.set(x,y,x+96,y+104);dst.set(0,0,width,height)
 if(angry){
 letters.color=color("8B243C");canvas.drawCircle(width*.5f,height*.5f,width*.48f,letters)
 letters.textSize=width*.2f;letters.color=color("FFE1AB");canvas.drawText("!",width*.91f,height*.35f,letters)
 }
 if(bite.isNotEmpty()){
 canvas.save();canvas.translate(width*.1f,height*.2f);canvas.scale(.8f,.8f)
 }
 canvas.drawBitmap(img,src,dst,ink)
 if(bite.isNotEmpty()){
 canvas.restore();letters.textSize=width*.17f;letters.color=color("302041")
 canvas.drawRoundRect(0f,0f,width.toFloat(),height*.23f,12f,12f,letters)
 letters.color=color("FFCCDD");canvas.drawText(bite,width*.5f,height*.18f,letters)
 }
 }
}
class Home:Activity(){
 companion object { @Volatile var open=false }
 lateinit var scroll:ScrollView
 var tab=0
 fun choices(items:List<String>,active:Int,act:(Int)->Unit){
    val strip=LinearLayout(this)
    items.forEachIndexed { i,title ->
        val item=Button(this).apply{
            text=title;isAllCaps=false;textSize=13f;minWidth=0;minimumWidth=0
            setPadding(0,0,0,0)
            setTextColor(color(if(active==i)"302041" else "FFF6FD"))
            background=round(if(active==i)"FFC2DA" else "37324F")
            setOnClickListener{act(i)}
        }
        strip.addView(item,LinearLayout.LayoutParams(0,dp(48),1f).apply{setMargins(dp(2),0,dp(2),0)})
    }
    add(strip)
 }
 fun visit(i:Int){
    tab=i
    body.removeAllViews()
    text("L U N A   /   P L A Y",13,"FFC2DA")
    choices(listOf("Home","Garden","Care","Settings"),i){if(it!=tab)visit(it)}
    scroll.scrollTo(0,0)
    if(i==1){
        text("Moonlit garden",26,"FFF7FC")
        text("Tap to plant a treat. Drag it to lead Luna through the stars, then lift your finger.")
        val garden=Garden(this)
        add(garden,dp(276))
        val names=listOf("Heart","Flower","Ruby","Blue")
        val selected=text("Heart · a little wave",16,"FFC2DA")
        choices(names,-1){n->
           garden.mode=n
           selected.text=listOf("Heart · a little wave","Flower · a curious sniff","Ruby · a double jump","Blue · look around")[n]
        }
        text("This garden works without floating windows or usage tracking.")
        return
    }
    if(i==0) overview()
    if(i==2) care()
    if(i==3) settingsPage()
 }
 fun overview(){
 pet=Sprite(this);body.addView(pet,dp(120),dp(130))
 text("Hello, Jagdish",28,"FFF7FC")
 state=text("",15,"D9C5FF")
 button("Start floating Luna",true){if(Settings.canDrawOverlays(this)){start("start");if(Build.VERSION.SDK_INT<33||checkSelfPermission("android.permission.POST_NOTIFICATIONS")==0)moveTaskToBack(true)}else start("start")}
 text("Allow display over other apps, then return and tap Start. Drag to move, tap to wave, double-tap to jump or hold to open controls.")
 button("Stop floating Luna"){p.edit().putBoolean("boot",false).apply();if(Fox.live) launch("stop") else stopService(Intent(this,Fox::class.java));recreate()}

 text("On other apps",20,"FFC2DA")
 choices(listOf("Explore","Perch","Stay"),p.getInt("motion",if(p.getBoolean("walk",true))0 else 2)){n->
 p.edit().putInt("motion",n).apply();visit(0)}
 text("Explore moves in all directions. Perch keeps Luna small at the edge. Stay keeps her where you drag her.")
 button("Open the garden"){visit(1)}
 }
 fun care(){
 text("Study & wellbeing",22,"FFC2DA")
 text("Water every 30 active minutes, study every hour. Sleep reminders every 10 minutes from 10:30 PM to 6 AM Nepal time.")
 button("Start 25-minute focus"){start("focus")}
 button("End focus"){p.edit().remove("focus").apply()}
 button("Preview study reminder"){start("preview")}
 text("Tough love",22,"FFC2DA")
 text("30 minutes across Instagram, Facebook, YouTube, TikTok, X or Reddit brings out angry Luna. Switching between these apps keeps the timer going. Other apps or locking reset it.")
 toggle("Spoken scolding","voice",true)
 button("Preview angry Luna · sound on if enabled"){start("anger")}
 text("Enable app timing and grant Usage Access below for automatic alerts. Speech uses an installed offline English voice at your media volume.")


 }
 fun settingsPage(){
 text("Movement & play",22,"FFC2DA")
 toggle("Tiny Luna","tiny")
 toggle("Faster adventures","fast")
 toggle("Battery saver","eco",true)
 toggle("Start after reboot","boot")
 text("Notification",22,"FFC2DA")
 toggle("Keep notification when Luna rests","keepCard",p.getBoolean("bsDate",true))
 toggle("Show BS date in Luna’s notification","bsDate",true)
 text("When enabled, Luna restores the notification after a swipe. The date follows Nepal time. Expand the notification to switch between Compact and Show scene. Luna saves this choice.")
 toggle("Surprise tricks","tricks",true)
 button("Show me a trick"){start("trick")}
 button("Give Luna a snack"){start("snack")}
 text("Viewing & scrolling",22,"FFC2DA")
 toggle("Manual movie timer","manual")
 text("While Luna runs, manual mode counts all unlocked time. Turn it off after your movie. A 30-second break appears every two hours.")
 toggle("Track social and movie time","auto")
 text("Optional Usage Access reveals the foreground app. Brave, YouTube and video players count even when paused or browsing. Social apps trigger a break after 30 minutes. No URLs or app history are saved.")
 button("Manage Usage Access"){settings(Settings.ACTION_USAGE_ACCESS_SETTINGS)}
 text("Reel helper",22,"FFC2DA")
 text("Optional. Needs app timing, Usage Access and the Luna Reel gestures accessibility service. The service can send swipes and checks window changes. It cannot see which Instagram page you’re on. Hold Luna only on Reels to swipe every 20 seconds, three times. Tap Luna to cancel. Stop before leaving Reels.")
 toggle("Allow Reel sessions","reels")
 button("Accessibility settings"){startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))}

 text("Offline   •   Luna Play 1.2",13)
 }
 lateinit var body:LinearLayout
 lateinit var state:TextView
 lateinit var pet:Sprite
 val h=Handler(Looper.getMainLooper())
 val p by lazy{prefs()}
 var frame=0
 val redraw=object:Runnable{override fun run(){
 if(tab==0) pet.pose=intArrayOf(0,1,2,3,4,5,0,24,25,26,27,0)[frame++%12]
 if(tab!=0){h.postDelayed(this,600);return}
 val left=(p.getLong("focus",0)-System.currentTimeMillis())/1000
 state.text=(if(Fox.live)"Luna is awake" else "Luna is resting")+"   ·   "+(if(left>0)"Study %02d:%02d".format(left/60,left%60) else "Viewing "+p.getLong("movie",0)/60000+" / 120 min")
 h.postDelayed(this,270)
 }}
 fun add(v:View,height:Int=-2){body.addView(v,LinearLayout.LayoutParams(-1,height).apply{bottomMargin=dp(9)})}
 fun text(s:String,size:Int=15,tint:String="D1CBE5")=TextView(this).apply{text=s;textSize=size.toFloat();gravity=Gravity.CENTER;setTextColor(color(tint));setPadding(0,dp(4),0,dp(4))}.also{add(it)}
 fun button(s:String,primary:Boolean=false,act:()->Unit){add(Button(this).apply{text=s;isAllCaps=false;textSize=16f;background=round(if(primary)"FFC2DA" else "35314E");setTextColor(color(if(primary)"241831" else "FFF2FB"));setOnClickListener{act()}},dp(53))}
 fun toggle(s:String,key:String,default:Boolean=false){add(Switch(this).apply{text=s;textSize=16f;minHeight=dp(49);isChecked=p.getBoolean(key,default);setOnCheckedChangeListener{_,v->p.edit().putBoolean(key,v).apply()
 if(key=="keepCard" || key=="bsDate"){
    if(key=="keepCard" && v && Build.VERSION.SDK_INT>=33 && checkSelfPermission("android.permission.POST_NOTIFICATIONS")!=0)
       requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"),1)
    syncCard()
 }}})}
 fun settings(action:String){try{startActivity(Intent(action,Uri.parse("package:$packageName")))}catch(_:Exception){startActivity(Intent(action))}}
 fun start(a:String){
 if(!Settings.canDrawOverlays(this)){settings(Settings.ACTION_MANAGE_OVERLAY_PERMISSION);return}
 if(Build.VERSION.SDK_INT>=33&&checkSelfPermission("android.permission.POST_NOTIFICATIONS")!=0&&!p.getBoolean("asked",false)){
 p.edit().putBoolean("asked",true).apply();requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"),1)}
 launch(a)
 }
 override fun onCreate(b:Bundle?){
 super.onCreate(b)
 scroll=ScrollView(this)
 scroll.setOnApplyWindowInsetsListener{v,i->v.setPadding(0,i.systemWindowInsetTop,0,i.systemWindowInsetBottom);i}
 body=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;gravity=Gravity.CENTER_HORIZONTAL;setPadding(dp(22),dp(24),dp(22),dp(32))}
 scroll.addView(body);setContentView(scroll)
 visit(b?.getInt("tab")?:0)
 }

 override fun onSaveInstanceState(out:Bundle){out.putInt("tab",tab);super.onSaveInstanceState(out)}
 override fun onResume(){super.onResume()
 if(!p.contains("keepCard")) p.edit().putBoolean("keepCard",p.getBoolean("bsDate",true)).apply()
 if(keepCard() && Build.VERSION.SDK_INT>=33 && checkSelfPermission("android.permission.POST_NOTIFICATIONS")!=0 && !p.getBoolean("asked",false)){
    p.edit().putBoolean("asked",true).apply()
    requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"),1)
 }
 syncCard()
 open=true;h.post(redraw)}
 override fun onPause(){open=false;h.removeCallbacks(redraw);super.onPause()}
}
