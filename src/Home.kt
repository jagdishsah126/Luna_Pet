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
 lateinit var body:LinearLayout
 lateinit var state:TextView
 lateinit var pet:Sprite
 val h=Handler(Looper.getMainLooper())
 val p by lazy{prefs()}
 var frame=0
 val redraw=object:Runnable{override fun run(){
 pet.pose=intArrayOf(0,1,2,3,4,5,0,24,25,26,27,0)[frame++%12]
 val left=(p.getLong("focus",0)-System.currentTimeMillis())/1000
 state.text=(if(Fox.live)"Luna is awake" else "Luna is resting")+"   ·   "+(if(left>0)"Study %02d:%02d".format(left/60,left%60) else "Viewing "+p.getLong("movie",0)/60000+" / 120 min")
 h.postDelayed(this,270)
 }}
 fun add(v:View,height:Int=-2){body.addView(v,LinearLayout.LayoutParams(-1,height).apply{bottomMargin=dp(9)})}
 fun text(s:String,size:Int=15,tint:String="D1CBE5")=TextView(this).apply{text=s;textSize=size.toFloat();gravity=Gravity.CENTER;setTextColor(color(tint));setPadding(0,dp(4),0,dp(4))}.also{add(it)}
 fun button(s:String,primary:Boolean=false,act:()->Unit){add(Button(this).apply{text=s;isAllCaps=false;textSize=16f;background=round(if(primary)"FFC2DA" else "35314E");setTextColor(color(if(primary)"241831" else "FFF2FB"));setOnClickListener{act()}},dp(53))}
 fun toggle(s:String,key:String,default:Boolean=false){add(Switch(this).apply{text=s;textSize=16f;minHeight=dp(49);isChecked=p.getBoolean(key,default);setOnCheckedChangeListener{_,v->p.edit().putBoolean(key,v).apply()}})}
 fun settings(action:String){try{startActivity(Intent(action,Uri.parse("package:$packageName")))}catch(_:Exception){startActivity(Intent(action))}}
 fun start(a:String){
 if(!Settings.canDrawOverlays(this)){settings(Settings.ACTION_MANAGE_OVERLAY_PERMISSION);return}
 if(Build.VERSION.SDK_INT>=33&&checkSelfPermission("android.permission.POST_NOTIFICATIONS")!=0&&!p.getBoolean("asked",false)){
 p.edit().putBoolean("asked",true).apply();requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"),1)}
 launch(a)
 }
 override fun onCreate(b:Bundle?){
 super.onCreate(b)
 val scroll=ScrollView(this)
 scroll.setOnApplyWindowInsetsListener{v,i->v.setPadding(0,i.systemWindowInsetTop,0,i.systemWindowInsetBottom);i}
 body=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;gravity=Gravity.CENTER_HORIZONTAL;setPadding(dp(22),dp(24),dp(22),dp(32))}
 scroll.addView(body);setContentView(scroll)
 text("L U N A    /    P O K H A R A",13,"FFC2DA")
 pet=Sprite(this);body.addView(pet,dp(120),dp(130))
 text("Hello, Jagdish",28,"FFF7FC")
 state=text("",15,"D9C5FF")
 button("Start floating Luna",true){start("start")}
 text("Allow display over other apps, then return and tap Start. Drag to move, tap to wave, double-tap to jump or hold to open controls.")
 button("Stop Luna"){p.edit().putBoolean("boot",false).apply();stopService(Intent(this,Fox::class.java));recreate()}
 toggle("Walk around","walk",true)
 toggle("Surprise tricks","tricks",true)
 button("Spin, dance or eat a word"){start("trick")}
 text("Tough love",22,"FFC2DA")
 text("30 minutes across Instagram, Facebook, YouTube, TikTok, X or Reddit brings out angry Luna. Switching between these apps keeps the timer going. Other apps or locking reset it.")
 toggle("Spoken scolding","voice",true)
 button("Preview angry Luna · sound on if enabled"){start("anger")}
 text("Enable app timing and grant Usage Access below for automatic alerts. Speech uses an installed offline English voice at your media volume.")

 toggle("Battery saver","eco",true)
 toggle("Start after reboot","boot")
 text("Study & wellbeing",22,"FFC2DA")
 text("Water every 30 active minutes, study every hour. Sleep reminders every 10 minutes from 10:30 PM to 6 AM Nepal time.")
 button("Start 25-minute focus"){start("focus")}
 button("End focus"){p.edit().remove("focus").apply()}
 button("Preview study reminder"){start("preview")}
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
 text("Offline   •   Luna Play 1.1",13)
 }
 override fun onResume(){super.onResume();h.post(redraw)}
 override fun onPause(){h.removeCallbacks(redraw);super.onPause()}
}
