package np.com.jagdishsah.luna.play

import android.content.Context
import android.graphics.*
import kotlin.math.*

/** Original lightweight vector characters, rendered with the existing 88 pose IDs.
 * Luna's existing sheet is preserved; no network, external art, or screen capture. */
object CastArt{
    private val p=Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val src=Rect()
    private var guestId=""
    private var guestBitmap:Bitmap?=null
    private val oval=RectF()
    private val path=Path()
    fun clearGuestCache(){guestBitmap?.recycle();guestBitmap=null;guestId=""}
    private fun ink(c:String){p.color=color(c);p.style=Paint.Style.FILL}
    private fun ellipse(c:Canvas,x:Float,y:Float,rx:Float,ry:Float,fill:String,outline:Boolean=true){
        oval.set(x-rx,y-ry,x+rx,y+ry);ink(fill);c.drawOval(oval,p)
        if(outline){p.style=Paint.Style.STROKE;p.strokeWidth=1.35f;p.color=color("392C49");c.drawOval(oval,p);p.style=Paint.Style.FILL}
    }
    private fun line(c:Canvas,col:String,w:Float,vararg points:Float){path.reset();path.moveTo(points[0],points[1]);for(i in 2 until points.size step 2)path.lineTo(points[i],points[i+1]);p.color=color(col);p.strokeWidth=w;p.style=Paint.Style.STROKE;p.strokeCap=Paint.Cap.ROUND;p.strokeJoin=Paint.Join.ROUND;c.drawPath(path,p);p.style=Paint.Style.FILL}
    private fun polygon(c:Canvas,fill:String,vararg coords:Float){path.reset();path.moveTo(coords[0],coords[1]);for(i in 2 until coords.size step 2)path.lineTo(coords[i],coords[i+1]);path.close();ink(fill);c.drawPath(path,p);p.color=color("392C49");p.strokeWidth=1.3f;p.style=Paint.Style.STROKE;c.drawPath(path,p);p.style=Paint.Style.FILL}
    fun draw(context:Context,c:Canvas,d:Rect,who:Companion,pose:Int){
        val frame=pose.coerceIn(0,87)
        if(who.id=="luna"){val x=frame%8*96;val y=frame/8*104;src.set(x,y,x+96,y+104);p.color=Color.WHITE;p.style=Paint.Style.FILL;c.drawBitmap(Art.get(context),src,d,p);return}
        c.save();c.translate(d.left.toFloat(),d.top.toFloat());c.scale(d.width()/96f,d.height()/104f)
        if(who.id.startsWith("guest-")){
            if(guestId!=who.id){guestBitmap?.recycle();guestBitmap=BitmapFactory.decodeFile(java.io.File(context.filesDir,"${who.id}.png").path);guestId=who.id}
            val image=guestBitmap
            if(image!=null){val scale=min(88f/image.width,100f/image.height);val w=image.width*scale;val h=image.height*scale
                val lift=if(frame/8==4)sin((frame%8).coerceAtMost(4)*Math.PI/4).toFloat()*6 else if(frame/8 in 1..2)abs(sin(frame%8*Math.PI/4).toFloat())*3 else 0f
                c.translate(48f,102f-lift);if(frame/8==2)c.scale(-1f,1f);oval.set(-w/2,-h,w/2,0f);p.color=Color.WHITE;p.style=Paint.Style.FILL;c.drawBitmap(image,null,oval,p);c.restore();return}
            c.restore();draw(context,c,d,companion(null),frame);return
        }
        val row=frame/8;val k=frame%8;val beat=sin(k*Math.PI/4).toFloat()
        val walk=row==1||row==2;val sleepy=frame==2||row==5;val bounce=if(row==4)sin(k.coerceAtMost(4)*Math.PI/4).toFloat()*8 else if(walk)abs(beat)*3 else 0f
        ellipse(c,48f,99f,27f,3f,"AA92BD",false)
        c.translate(48f,96f-bounce);if(row==2)c.scale(-1f,1f)
        if(who.id=="alya"||who.id=="mahiru")girl(c,who.id=="alya",row,beat,walk,sleepy,frame)
        else animal(c,who.id,row,beat,walk,sleepy,frame)
        c.restore()
    }
    private fun gaze(frame:Int):Pair<Float,Float>{val a=(frame-72)*Math.PI/8;return if(frame>=72)Pair(sin(a).toFloat()*2f,-cos(a).toFloat()*1.8f) else 0f to 0f}
    private fun girl(c:Canvas,alya:Boolean,row:Int,beat:Float,walk:Boolean,sleepy:Boolean,frame:Int){
        val hair=if(alya)"EFF1F8" else "F0C77C";val shadow=if(alya)"A8B5D1" else "C99552";val eye=if(alya)"5E98CE" else "B88A4D";val ribbon=if(alya)"7B91C9" else "E5A5A7"
        // hair behind the shoulders, two distinctive side silhouettes
        ellipse(c,0f,-56f,29f,36f,shadow)
        for(s in listOf(-1f,1f)){ellipse(c,s*24,-41f,7.5f,22f,hair);ellipse(c,s*13+(if(walk)s*beat*5 else 0f),-3f,8f,5f,"42354E")}
        polygon(c,"EEEAF3",-19f,-39f,19f,-39f,22f,-13f,-22f,-13f)
        polygon(c,if(alya)"586EAD" else "B797A7",-20f,-22f,20f,-22f,27f,-8f,-27f,-8f)
        line(c,"392C49",1.5f,-12f,-20f,-14f,-10f);line(c,"392C49",1.5f,12f,-20f,14f,-10f)
        for(s in listOf(-1f,1f)){val raised=row==3&&s>0||row==4||row==6
            line(c,"392C49",8f,s*18,-33f,s*(if(raised)29 else 26),if(raised)-49f else -23f+beat*2)
            line(c,"EEEAF3",5.4f,s*18,-33f,s*(if(raised)29 else 26),if(raised)-49f else -23f+beat*2)
            ellipse(c,s*(if(raised)29 else 26),if(raised)-49f else -23f+beat*2,3.7f,4f,"FFE4D1")}
        polygon(c,ribbon,0f,-35f,-8f,-40f,-9f,-30f,0f,-34f,9f,-30f,8f,-40f)
        c.save();c.translate(beat*.6f,if(sleepy)3f else 0f)
        ellipse(c,0f,-59f,24f,25f,"FFE5D6")
        // original swept bangs and contrasting hair accents
        polygon(c,hair,-26f,-63f,-23f,-79f,-9f,-88f,10f,-88f,26f,-76f,29f,-57f,14f,-65f,8f,-75f,0f,-65f,-4f,-78f,-15f,-60f,-21f,-68f)
        if(alya){line(c,"8CA1CD",2f,16f,-78f,24f,-72f);line(c,"FFFFFF",1.5f,-16f,-81f,-8f,-85f)}else{ellipse(c,22f,-74f,5f,3f,"F7EBDB");line(c,"F7E1A6",2f,-20f,-75f,-9f,-83f)}
        val (gx,gy)=gaze(frame)
        for(s in listOf(-1f,1f)){val x=s*10f
            if(sleepy||row==4) line(c,"54425B",1.7f,x-5f,-61f,x,-58f,x+5f,-61f)
            else{ellipse(c,x,-61f,6.5f,8f,"FFFDFC");ellipse(c,x+gx,-60.5f+gy,4.1f,6f,eye,false);ellipse(c,x+gx-1.3f,-63+gy,1.6f,2f,"FFFFFF",false)}
            ellipse(c,s*16,-52f,4.3f,2.1f,"EFA5A8",false)}
        if(row==5)line(c,"81576C",1.3f,-3f,-48f,0f,-49f,3f,-48f)else line(c,"81576C",1.3f,-4f,-49f,0f,-47f,4f,-49f)
        c.restore()
    }
    private fun animal(c:Canvas,id:String,row:Int,beat:Float,walk:Boolean,sleepy:Boolean,frame:Int){
        val rabbit=id=="tara";val cat=id=="kalo";val base=if(rabbit)"F2D7E8" else if(cat)"50466D" else "E98A54"
        val accent=if(cat)"DACFEE" else if(rabbit)"FFF3F7" else "FFF1D4";val scarf=if(cat)"E4B75E" else if(rabbit)"947FE2" else "54BEAC"
        if(cat){line(c,"392C49",12f,-17f,-14f,-35f,-20f,-40f,-37f,-36f,-49f);line(c,base,8f,-17f,-14f,-35f,-20f,-40f,-37f,-36f,-49f)}
        else if(rabbit)ellipse(c,-22f,-14f,11f,10f,accent)
        else{ellipse(c,-25f,-21f,15f,23f,"9B5550");for(i in 0..2)ellipse(c,-25f,-32f+i*12,12f,3f,base,false)}
        for(s in listOf(-1f,1f))ellipse(c,s*12+(if(walk)s*beat*5 else 0f),-3f,9f,5f,base)
        ellipse(c,0f,-23f,23f,24f,base);ellipse(c,0f,-18f,13f,15f,accent,false)
        for(s in listOf(-1f,1f)){val raised=row==3&&s>0||row==4||row==6;ellipse(c,s*(if(raised)25 else 20),if(raised)-35f else -19f+beat*2,7f,11f,base)}
        ellipse(c,0f,-39f,24f,7f,scarf);ellipse(c,0f,-35f,4f,4f,"FFD982")
        c.save();c.translate(beat*.8f,if(sleepy)4f else 0f)
        for(s in listOf(-1f,1f)){if(rabbit){ellipse(c,s*17,-77f,8f,20f,base);ellipse(c,s*17,-77f,4.5f,14f,"E8A9C9",false)}
            else if(cat){polygon(c,base,s*11,-68f,s*23,-93f,s*32,-67f);polygon(c,"D89CB9",s*19,-70f,s*23,-82f,s*28,-69f)}
            else{ellipse(c,s*24,-72f,13f,14f,accent);ellipse(c,s*24,-72f,8f,8f,"8E4948",false)}}
        ellipse(c,0f,-57f,31f,25f,base)
        if(!cat&&!rabbit){ellipse(c,-17f,-56f,12f,13f,accent,false);ellipse(c,17f,-56f,12f,13f,accent,false)}
        if(cat)polygon(c,"E8C579",0f,-77f,2f,-72f,7f,-70f,2f,-68f,0f,-63f,-2f,-68f,-7f,-70f,-2f,-72f)
        val (gx,gy)=gaze(frame)
        for(s in listOf(-1f,1f)){val x=s*12f;if(sleepy||row==4)line(c,"392C49",1.8f,x-5,-58f,x,-56f,x+5,-58f)
            else{ellipse(c,x,-58f,6f,8f,if(cat)"F4D68D" else "FFFDFC");ellipse(c,x+gx,-58f+gy,3.5f,5.3f,"392C49",false);ellipse(c,x+gx-1,-60+gy,1.2f,1.6f,"FFFFFF",false)}
            ellipse(c,s*20,-49f,5f,2f,"E8A0AA",false)}
        ellipse(c,0f,-48f,10f,7f,accent,false);ellipse(c,0f,-50f,3f,2.2f,"392C49",false)
        line(c,"392C49",1.4f,-4f,-44f,0f,-42f,4f,-44f);c.restore()
    }
}
