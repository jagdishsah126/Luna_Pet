package np.com.jagdishsah.luna.play
import android.accessibilityservice.*
import android.graphics.Path
import android.view.accessibility.AccessibilityEvent
import android.os.SystemClock
import android.app.KeyguardManager
import android.os.PowerManager

class Reels: AccessibilityService(){
 companion object{var connected:Reels?=null;const val IG="com.instagram.android"}
 var instagram=false
 var left=0
 var due=0L
 override fun onServiceConnected(){connected=this}
 override fun onAccessibilityEvent(e:AccessibilityEvent){
   instagram=e.packageName?.toString()==IG
   if(!instagram)cancel()
 }
 fun cancel(){left=0}
 override fun onInterrupt(){cancel()}
 override fun onDestroy(){cancel();connected=null;super.onDestroy()}
 fun begin():Boolean{
   if(!instagram||!access()||!prefs().getBoolean("reels",false))return false
   left=3;due=SystemClock.elapsedRealtime()+20000;return true
 }
 fun advance(app:String){
   if(left==0)return
   if(!instagram||app!=IG||!Fox.live||!prefs().getBoolean("reels",false)||
    !getSystemService(PowerManager::class.java)!!.isInteractive||
    getSystemService(KeyguardManager::class.java)!!.isKeyguardLocked){cancel();return}
   val now=SystemClock.elapsedRealtime()
   if(now<due)return
   if(now-due>2500||!access()){cancel();return}
   val m=resources.displayMetrics
   val x=m.widthPixels*.46f
   val path=Path().apply{moveTo(x,m.heightPixels*.72f);lineTo(x,m.heightPixels*.26f)}
   val swipe=GestureDescription.Builder().addStroke(GestureDescription.StrokeDescription(path,0,310)).build()
   left--;due=now+20000
   if(!dispatchGesture(swipe,null,null))cancel()
 }
}
