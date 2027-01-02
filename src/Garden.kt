package np.com.jagdishsah.luna.play

import android.content.Context
import android.graphics.*
import android.view.*
import android.os.SystemClock
import kotlin.math.*

/** A local touchscreen playground. No gesture or pixel access outside this view. */
class Garden(c:Context):View(c){
    val brush=Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    val sheet=Art.get(c)
    val src=Rect()
    val dst=Rect()
    val heart=Path().apply{
        moveTo(0f,1f)
        cubicTo(-2.2f,-.5f,-.6f,-1.65f,0f,-.5f)
        cubicTo(.6f,-1.65f,2.2f,-.5f,0f,1f)
    }
    var cat=Point(0,0)
    var goal:Point?=null
    var mood=0
    var count=0
    var arrive=0L
    var mode=0
    var last=0L
    var dragging=false
    var half=c.dp(36)
    var sky:Shader?=null
    override fun onSizeChanged(w:Int,h:Int,oldw:Int,oldh:Int){
        half=min(context.dp(36),min(w,h)/5)
        cat=Point(w/2,h/2);goal=null
        sky=LinearGradient(0f,0f,0f,h.toFloat(),color("272047"),color("524477"),Shader.TileMode.CLAMP)
    }
    fun target(x:Float,y:Float){
        goal=Point(x.toInt().coerceIn(half,width-half),y.toInt().coerceIn(half,height-half))
        invalidate()
    }
    override fun onTouchEvent(e:MotionEvent):Boolean{
        when(e.actionMasked){
            MotionEvent.ACTION_DOWN->{parent.requestDisallowInterceptTouchEvent(true);dragging=true;target(e.x,e.y)}
            MotionEvent.ACTION_MOVE->target(e.x,e.y)
            MotionEvent.ACTION_UP->{dragging=false;performClick();invalidate()}
            MotionEvent.ACTION_CANCEL->{dragging=false;goal=null;invalidate()}
        }
        return true
    }
    override fun performClick():Boolean{super.performClick();return true}
    fun charm(c:Canvas,x:Float,y:Float,size:Float,k:Int){
        c.save();c.translate(x,y);c.scale(size,size)
        when(k){
            0->{brush.color=color("FF80A9");c.drawPath(heart,brush)}
            1->{brush.color=color("FFB6DC");repeat(5){c.drawCircle(0f,-.61f,.49f,brush);c.rotate(72f)}
                brush.color=color("FFDF85");c.drawCircle(0f,0f,.36f,brush)}
            else->{brush.color=if(k==2)color("EF4565") else color("55BEFF")
                c.drawCircle(0f,0f,.88f,brush);brush.color=Color.WHITE;c.drawCircle(-.23f,-.26f,.17f,brush)}
        }
        c.restore()
    }
    override fun onDraw(c:Canvas){
        brush.shader=sky
        c.drawRoundRect(0f,0f,width.toFloat(),height.toFloat(),context.dp(22).toFloat(),context.dp(22).toFloat(),brush)
        brush.shader=null
        brush.color=color("AFA1D5")
        repeat(38){c.drawCircle((it*113%width).toFloat(),(it*197%height).toFloat(),(it%3+1).toFloat(),brush)}
        brush.color=color("FFEABD");c.drawCircle(width*.86f,height*.17f,half*.5f,brush)
        brush.color=Color.WHITE;brush.textSize=context.dp(14).toFloat()
        c.drawText("Garden  ·  $count caught",context.dp(16).toFloat(),context.dp(26).toFloat(),brush)
        val t=SystemClock.elapsedRealtime()
        val dt=(t-last).coerceIn(1,50);last=t
        val g=goal
        var frame=0
        if(g!=null){
            val dx=g.x-cat.x; val dy=g.y-cat.y
            cat=toward(cat.x,cat.y,g,max(2,(dt*context.dp(290)/1000).toInt()))
            frame=(if(dx>=0)8 else 16)+(t/85%8).toInt()
            if(cat==g){
                frame=gazePose(dx.toFloat(),dy.toFloat())
                if(!dragging){mood=mode;goal=null;count++;arrive=t}
            }
            charm(c,g.x.toFloat(),g.y.toFloat(),half*.43f,mode)
        }else if(t-arrive in 0..1099 && count>0){
            val u=(t-arrive)/1100f
            frame=when(mood){0->24+(u*8).toInt()%4;1->48+(u*6).toInt();2->32+(u*10).toInt()%5;else->72+(u*16).toInt()}
            repeat(6){val a=it*Math.PI/3+u;val d=half*(.7+u)
                charm(c,cat.x+(cos(a)*d).toFloat(),cat.y+(sin(a)*d).toFloat(),half*.27f*(1-u),mood)}
        }
        val x=frame%8*96;val y=frame/8*104
        src.set(x,y,x+96,y+104)
        dst.set(cat.x-half,cat.y-half,cat.x+half,cat.y+half)
        brush.color=Color.WHITE
        c.drawBitmap(sheet,src,dst,brush)
        if(goal!=null||count>0&&t-arrive<1100)postInvalidateDelayed(32)
    }
}
