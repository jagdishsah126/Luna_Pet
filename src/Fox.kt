package np.com.jagdishsah.luna.play
import android.app.*
import android.app.usage.*
import android.content.*
import android.graphics.PixelFormat
import android.os.*
import android.provider.Settings
import android.view.*
import android.widget.*
import java.util.ArrayDeque
import kotlin.math.*

class Fox:Service(){
 companion object{@Volatile var live=false}
 override fun onBind(i:Intent?)=null
 val h=Handler(Looper.getMainLooper())
 val p by lazy{prefs()}
 val wm by lazy{getSystemService(WindowManager::class.java)!!}
 val power by lazy{getSystemService(PowerManager::class.java)!!}
 val battery by lazy{getSystemService(BatteryManager::class.java)!!}
 val keyguard by lazy{getSystemService(KeyguardManager::class.java)!!}
 val clock by lazy{Clock(p.getLong("block",0),p.getLong("movie",0))}
 val pet by lazy{Sprite(this)}
 fun params(w:Int,height:Int,still:Boolean=false)=WindowManager.LayoutParams(w,height,2038,
 WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or (if(still)WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE else 0),PixelFormat.TRANSLUCENT)
 val pos by lazy{params(dp(85),dp(92)).apply{gravity=Gravity.TOP or Gravity.LEFT;x=p.getInt("x",resources.displayMetrics.widthPixels-width-dp(14));y=p.getInt("y",resources.displayMetrics.heightPixels/2)}}
 val card by lazy{LinearLayout(this).apply{gravity=Gravity.CENTER;orientation=LinearLayout.VERTICAL;background=round("29243F");setPadding(dp(16),dp(12),dp(16),dp(16))}}
 val face by lazy{Sprite(this)}
 val msg by lazy{TextView(this).apply{textSize=17f;gravity=Gravity.CENTER;setTextColor(color("FFF3FB"))}}
 var last=SystemClock.elapsedRealtime()
 var lastInteraction=last
 var lastPat=0L
 private var tones:android.media.ToneGenerator?=null
 private fun sound(){if(!p.getBoolean("petSounds",false)||low||power.isPowerSaveMode||night(minute(System.currentTimeMillis()))||p.getLong("focus",0)>System.currentTimeMillis())return
 try{val gen=tones?:android.media.ToneGenerator(android.media.AudioManager.STREAM_MUSIC,30).also{tones=it};val tone=when(character().id){"pipal","alya"->android.media.ToneGenerator.TONE_PROP_BEEP2;"tara","mahiru"->android.media.ToneGenerator.TONE_PROP_ACK;else->android.media.ToneGenerator.TONE_PROP_BEEP};gen.startTone(tone,100)}catch(_:RuntimeException){}}
 var lastWho=""
 var lastDrift=SystemClock.elapsedRealtime()
 var lastPoll=0L
 var lastSave=0L
 var currentApp=""
 var low=false
 var charging=false
 var awake=false
 var row=3
 var step=0
 val trail=Trail()
 var target:Point?=null
 var rest=0L
 var previewUntil=0L
 var previousMode=-1
 fun resize(mode:Int){
    val size=dp(if(mode==1)52 else if(p.getBoolean("tiny",false))60 else 85)
    if(pos.width!=size||mode!=previousMode){
      previousMode=mode
      target=null
      pos.width=size;pos.height=size*13/12
      move()
    }
 }
 fun wander(t:Long,eco:Boolean):Long{
    if(t<rest){pet.pose=if(step++%8==0)2 else 0;return 250}
    val m=resources.displayMetrics
    val goal=target?:trail.choose(m.widthPixels-pos.width,m.heightPixels-pos.height-dp(54)).also{target=it}
    val pace=if(p.getBoolean("fast",false))11 else 7
    val next=toward(pos.x,pos.y,goal,dp(pace))
    pet.pose=(if(goal.x>=pos.x)8 else 16)+step++%8
    pos.x=next.x;pos.y=next.y;move()
    if(next==goal){
       target=null
       rest=t+kotlin.random.Random.nextLong(2400,5600)
       play(listOf(3,4,6,8).random())
    }
    return if(eco)125 else 75
 }
 var dragging=false
 var until=0L
 var text=""
 var alert:Kind?=null
 val pending=ArrayDeque<Kind>()
 fun play(n:Int){row=n;step=0;lastInteraction=SystemClock.elapsedRealtime()}
 fun home(){startActivity(Intent(this,Home::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP))}
 fun move(){
 val m=resources.displayMetrics
 val maxX=max(0,m.widthPixels-pos.width)
 pos.x=pos.x.coerceIn(0,maxX)
 pos.y=pos.y.coerceIn(0,max(0,m.heightPixels-pos.height-dp(54)))

 if(pet.parent!=null)wm.updateViewLayout(pet,pos)
 }
 fun gestures(){
 var x=0f;var y=0f;var ox=0;var oy=0
 val detector=GestureDetector(this,object:GestureDetector.SimpleOnGestureListener(){
 override fun onDown(e:MotionEvent)=true
 override fun onSingleTapConfirmed(e:MotionEvent):Boolean{val t=SystemClock.elapsedRealtime();if(t-lastPat>=4000){record("pat");lastPat=t;sound()};play(3);return true}
 override fun onDoubleTap(e:MotionEvent):Boolean{val t=SystemClock.elapsedRealtime();if(t-lastPat>=4000){record("pat");lastPat=t;sound()};play(4);return true}
 override fun onLongPress(e:MotionEvent){
 val r=Reels.connected
 if(currentApp==Reels.IG&&r!=null&&r.begin()){
 Toast.makeText(this@Fox,"3 swipes · 20 seconds apart · tap Luna to stop",Toast.LENGTH_LONG).show()
 }else home()
 }
 })
 pet.setOnTouchListener{_,e->
 detector.onTouchEvent(e)
 when(e.actionMasked){
 MotionEvent.ACTION_DOWN->{
 val r=Reels.connected
 if(r!=null&&r.left>0){r.cancel();Toast.makeText(this,"Reel session stopped",Toast.LENGTH_SHORT).show()}
 clearTrick();target=null;rest=SystemClock.elapsedRealtime()+5000;dragging=true;x=e.rawX;y=e.rawY;ox=pos.x;oy=pos.y;lastInteraction=SystemClock.elapsedRealtime()}
 MotionEvent.ACTION_MOVE->{pos.x=ox+(e.rawX-x).toInt();pos.y=oy+(e.rawY-y).toInt();move();pet.pose=gazePose(e.rawX-x,e.rawY-y)}
 MotionEvent.ACTION_UP,MotionEvent.ACTION_CANCEL->{dragging=false;p.edit().putInt("x",pos.x).putInt("y",pos.y).apply();if(abs(e.rawX-x)+abs(e.rawY-y)>dp(24))play(6)}
 };true}
 }
 override fun onCreate(){
 super.onCreate()
 val nm=getSystemService(NotificationManager::class.java)!!
 nm.createNotificationChannel(NotificationChannel("fox","Floating Luna",NotificationManager.IMPORTANCE_LOW))
 refreshDate(System.currentTimeMillis(), true)
 }
 private var shownDay = Long.MIN_VALUE
 private var shownPhase = -1
 private var shownDate = false
 private var shownWho = ""
 private fun refreshDate(now: Long, initial: Boolean = false) {
 val day = nepalDay(now)
 val phase = skyPhase(now)
 val enabled = p.getBoolean("bsDate", true)
 val who=character().id
 if (!initial && day == shownDay && phase == shownPhase && enabled == shownDate && who == shownWho) return
 shownWho=who
 shownDay = day
 shownPhase = phase
 shownDate = enabled
 val date = if (enabled) bsDate(day) else null
 val open = PendingIntent.getActivity(this,0,Intent(this,Home::class.java),PendingIntent.FLAG_IMMUTABLE)
 val notification = skyNotification(phase, date, day, open)
 if (initial) startForeground(1, notification)
 else getSystemService(NotificationManager::class.java)!!.notify(1, notification)
 }
 override fun onStartCommand(intent:Intent?,flags:Int,id:Int):Int{
 if(intent?.action=="stop"||!Settings.canDrawOverlays(this)){
 if(intent?.action=="stop")p.edit().putBoolean("boot",false).apply()
 if(keepCard()) stopForeground(STOP_FOREGROUND_DETACH)
 stopSelf();return START_NOT_STICKY}
 if(!live){
 prepare();gestures();card.addView(face,dp(86),dp(94));card.addView(msg)
 charging=battery.isCharging
 live=true;h.post(loop)
 }
 when(intent?.action){
 "anger"->pending.addFirst(Kind.SCROLL)
 "snack","trick"->{clearTrick();if(intent.action=="snack")trick=1;begin();if(intent.action=="snack"){trick=2;word=character().snack;record("snack")};previewUntil=SystemClock.elapsedRealtime()+2300;row=0;lastInteraction=SystemClock.elapsedRealtime()}
 "preview"->pending.add(Kind.STUDY)
 "focus"->{startFocus();play(7)}
 }
 return START_STICKY
 }
 fun save(){p.edit().putLong("block",clock.block).putLong("movie",clock.movie).apply()}
 val streak=Streak()
 var cursor=0L
 var voice:android.speech.tts.TextToSpeech?=null
 var ready=false
 fun prepare(){
 if(voice!=null||!p.getBoolean("voice",true))return
 voice=android.speech.tts.TextToSpeech(this){status->h.post{
 val t=voice
 if(t!=null&&status==0){
 val v=t.voices?.firstOrNull{it.locale.language=="en"&&!it.isNetworkConnectionRequired&&!it.features.orEmpty().contains("notInstalled")}
 if(v!=null){ready=t.setVoice(v)==0;t.setPitch(1.18f);t.setSpeechRate(1.1f)}
 }
 }}
 }
 fun angry(){
 if(!p.getBoolean("voice",true))return
 val name=owner()
 val line=listOf("$name! Enough scrolling! Put the phone down. Now!","Hey, $name! Thirty minutes! Your books miss you. Take a break!","$name! Put down the screen! Get up and stretch!").random()
 fun speak(){if(ready&&alert==Kind.SCROLL&&p.getBoolean("voice",true))voice?.speak(line,0,null,"luna")}
 if(ready)speak() else {prepare();h.postDelayed({speak()},1700)}
 }
 var nextTrick=SystemClock.elapsedRealtime()+12000
 var trick=-1
 var started=0L
 var word=""
 fun begin(){
 val routine=when(character().id){"pipal"->intArrayOf(1,3,0,4,2,5);"tara"->intArrayOf(4,5,3,1,2,0);"kalo"->intArrayOf(4,0,2,5,1,3);"alya"->intArrayOf(4,1,5,3,2,0);"mahiru"->intArrayOf(5,4,1,3,2,0);else->intArrayOf(0,1,2,3,4,5)}
 trick=if(bond().mood=="Sleepy")5 else routine[(routine.indexOf(trick)+1)%routine.size];started=SystemClock.elapsedRealtime()
 word=listOf("reels","scroll","bugs","code","snack","exam").random()
 }
 fun clearTrick(){
 started=0;pet.bite="";pet.rotation=0f;pet.scaleX=1f;pet.scaleY=1f;pet.invalidate()
 nextTrick=SystemClock.elapsedRealtime()+kotlin.random.Random.nextLong(17000,44000)
 }
 fun perform(now:Long):Boolean{
 val f=((now-started)/85).toInt()
 if(f>=24){clearTrick();return false}
 val beat=sin(f*Math.PI/4).toFloat()
 when(trick){
 0->{pet.pose=32+f%5;pet.rotation=15f*f;pet.scaleX=.71f;pet.scaleY=.71f}
 1->{pet.pose=24+f%4;pet.rotation=beat*19;pet.scaleX=.85f;pet.scaleY=.85f+beat*.09f}
 2->{pet.pose=if(f%4<2)2 else 0;pet.bite=word.dropLast(min(word.length,f/4));pet.rotation=beat*5;pet.invalidate()}
 3->pet.pose=32+f%5
 4->pet.pose=72+f%16
 5->{pet.pose=48+f%6;pet.rotation=beat*12;pet.scaleY=.86f+beat*.12f}
 }
 return true
 }
 fun usage(now:Long){
 if(!p.getBoolean("auto",false)||!access()){
 currentApp="";cursor=0;streak.reset();Reels.connected?.cancel();return}
 val first=cursor==0L||now<cursor||now-cursor>5000
 if(first){streak.reset();currentApp=""}
 val events=getSystemService(UsageStatsManager::class.java)!!.queryEvents(if(first)now-60000 else cursor,now)?:return
 val e=UsageEvents.Event()
 fun track(t:Long){
 if(streak.advance(t,currentApp))pending.addFirst(Kind.SCROLL)
 }
 while(events.hasNextEvent()){
 events.getNextEvent(e)
 if(e.eventType==1){
 currentApp=e.packageName?:""
 if(!first)track(e.timeStamp)
 }
 if(e.eventType==2&&currentApp==e.packageName)currentApp=""
 }
 cursor=now
 track(now)
 }
 fun show(k:Kind,elapsed:Long){
 Reels.connected?.cancel()
 clearTrick()
 val big=k==Kind.SCROLL
 val size=if(big)min(dp(248),resources.displayMetrics.heightPixels/3) else dp(86)
 face.layoutParams=LinearLayout.LayoutParams(size,size*13/12)
 face.angry=big;face.invalidate()
 card.background=round(if(big)"52172D" else "29243F")
 msg.textSize=if(big)21f else 17f
 alert=k;until=elapsed+k.secs*1000
 text=when(k){
 Kind.STUDY->{val i=p.getInt("quote",0);p.edit().putInt("quote",(i+1)%240).apply();"Water + study time\n\n"+quote(i)}
 Kind.BED->"My eyes are closing, ${owner()}.\nLet’s call it a night."
 Kind.WATER->"Water break\n\nTake a sip, ${owner()}."
 Kind.FOCUS->"25 minutes done!\nStretch a little."
 Kind.SCROLL->"${owner().uppercase(java.util.Locale.ROOT)}! ENOUGH!\n30 minutes already.\nPut the phone down!"
 Kind.MOVIE->"Two hours of viewing.\nPause and give your eyes a break."
 }
 val box=params(min(dp(340),resources.displayMetrics.widthPixels-dp(24)),-2,true)
 box.gravity=Gravity.CENTER
 wm.addView(card,box)
 if(big)angry()
 }
 fun hide(){voice?.stop();face.rotation=0f;if(card.parent!=null)wm.removeViewImmediate(card);alert=null}
 fun update():Long{
 val elapsed=SystemClock.elapsedRealtime()
 val now=System.currentTimeMillis()
 val dt=(elapsed-last).coerceIn(0L,2000L);last=elapsed
 if(!power.isInteractive||keyguard.isKeyguardLocked){
 refreshDate(now)
 if(awake){dragging=false;target=null;clearTrick();cursor=0;streak.reset();Reels.connected?.cancel();save();awake=false;currentApp="";if(alert!=null)pending.addFirst(alert!!);hide();if(pet.parent!=null)wm.removeViewImmediate(pet)}
 return 2000}
 if(!awake){pet.visibility=View.INVISIBLE;move();if(pet.parent==null)wm.addView(pet,pos);awake=true;play(3);lastPoll=0}
 if(elapsed-lastPoll>=1000||lastPoll==0L){
 lastPoll=elapsed
 val who=character().id
 if(who!=lastWho){lastWho=who;clearTrick();row=0;step=0;target=null;pet.invalidate();face.invalidate()}
 refreshDate(now)
 try{usage(now)}catch(_:SecurityException){currentApp=""}
 val charge=battery.isCharging
 val tired=!charge&&battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY) in 0..20
 if(charge&&!charging)play(4) else if(tired&&!low)play(5)
 low=tired;charging=charge
 }
 Reels.connected?.advance(currentApp)
 val d=day(now)
 if(p.getLong("day",-1)!=d){clock.movie=0;p.edit().putLong("day",d).putLong("movie",0).apply()}
 pending.addAll(clock.step(now,dt,p.getBoolean("manual",false)||movieApp(currentApp),false))
 if(p.contains("focus") && p.getLong("focus",Long.MAX_VALUE)<=now){pending.add(Kind.FOCUS);record("study",p.getString("focus-v2-who",character().id)?:character().id,p.getInt("focus-v2-hour",-1),clearFocus=true)}
 if(elapsed-lastSave>10000){save();lastSave=elapsed}
 if(alert!=null&&elapsed>=until)hide()
 if(alert==null&&pending.isNotEmpty())show(pending.removeFirst(),elapsed)
 val a=alert
 if(a!=null){
 val frame=(elapsed/250%6).toInt()
 face.rotation=if(a==Kind.SCROLL) (if(frame%2==0) -6f else 6f) else 0f
 face.pose=when(a){Kind.SCROLL->if(frame%3==0)58 else 57;Kind.BED->if(frame==0)1 else 2;Kind.WATER->48+frame;Kind.STUDY->56+frame;else->64+frame}
 msg.text=text+"\n\n"+((until-elapsed+999)/1000)+" s"
 }
 if(dragging)return 150
 val mode=p.getInt("motion",if(p.getBoolean("walk",true))0 else 2)
 val active=p.getLong("focus",0)>now
 if(elapsed-lastDrift>=120000){lastDrift=elapsed;record(if(active||low||night(minute(now))||pet.visibility!=View.VISIBLE)"rest" else "idle")}
 val perch=mode==1||active||low
 resize(if(perch)1 else mode)
 if(perch){
    val right=(resources.displayMetrics.widthPixels-pos.width).coerceAtLeast(0)
    val edge=if(pos.x>right/2)right else 0
    if(pos.x!=edge){pos.x=edge;move()}
 }
 val preview=elapsed<previewUntil
 val visible=a==null&&(!Home.open||preview)
 if(visible!=(pet.visibility==View.VISIBLE))pet.visibility=if(visible)View.VISIBLE else View.INVISIBLE
 if(!visible)return if(a==null)400 else 250
 val idle=elapsed-lastInteraction
 val eco=low||power.isPowerSaveMode||p.getBoolean("eco",true)
 if((perch||power.isPowerSaveMode)&&!preview&&started!=0L)clearTrick()
 if(started!=0L&&perform(elapsed))return 82
 if(p.getBoolean("tricks",true)&&!perch&&!power.isPowerSaveMode&&row==0&&elapsed>=nextTrick&&(mode==0||idle<90000)&&!night(minute(now))){begin();return 50}
 if(row>0){
 pet.pose=row*8+step;step++
 if(step>=intArrayOf(6,8,8,4,5,8,6,6,6)[row]){step=0;row=0}
 return 105}
 val walking=mode==0&&!perch&&!power.isPowerSaveMode
 if(napAt(now,idle,low,walking)){pet.pose=2;return 900}
 if(walking&&idle>1800)return wander(elapsed,eco)
 pet.pose=(if(active)56 else 0)+step++%6
 return if(eco&&a==null)290 else 160
 }
 val loop=object:Runnable{override fun run(){
 if(!Settings.canDrawOverlays(this@Fox)){stopSelf();return}
 try{h.postDelayed(this,update())}catch(_:WindowManager.BadTokenException){stopSelf()}catch(_:SecurityException){stopSelf()}
 }}
 override fun onConfigurationChanged(c:android.content.res.Configuration){super.onConfigurationChanged(c);dragging=false;target=null;move()}
 override fun onDestroy(){
 h.removeCallbacksAndMessages(null);if(live){save();hide();if(pet.parent!=null)wm.removeViewImmediate(pet)}
 Reels.connected?.cancel();voice?.shutdown();voice=null;tones?.release();tones=null;live=false;syncCard();super.onDestroy()
 }
}
