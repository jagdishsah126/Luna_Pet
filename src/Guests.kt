package np.com.jagdishsah.luna.play

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import java.io.File
import java.util.UUID

private val guestPattern=Regex("guest-[0-9a-f]{32}")
fun Context.guestCompanions():List<Companion> = prefs().getStringSet("guests-v2",emptySet()).orEmpty().filter{guestPattern.matches(it)}.sorted().take(12).mapNotNull{id->
    if(!File(filesDir,"$id.png").isFile)null else Companion(id,ownerName(prefs().getString("guest-name-$id","Guest")),"Imported portrait","Treat","Good to see you!","Let's work on one small step.")
}
fun Context.lookupCompanion(id:String?):Companion {
    if(id!=null&&guestPattern.matches(id)&&prefs().getStringSet("guests-v2",emptySet()).orEmpty().contains(id)&&File(filesDir,"$id.png").isFile)
        return Companion(id,ownerName(prefs().getString("guest-name-$id","Guest")),"Imported portrait","Treat","Good to see you!","Let’s work on one small step.")
    return companion(id)
}
fun journalId(id:String)=if(guestPattern.matches(id))id else companion(id).id
fun Context.saveGuest(uri:Uri,name:String){
    require(guestCompanions().size<12)
    val temp=File.createTempFile("guest-import-",".img",cacheDir)
    var final:File?=null
    var committed=false
    try{
        contentResolver.openInputStream(uri)?.use{input->temp.outputStream().use{out->
            val buf=ByteArray(16384);var total=0
            while(true){val n=input.read(buf);if(n<0)break;total+=n;require(total<=8*1024*1024);out.write(buf,0,n)}
        }}?:error("Missing image")
        val bounds=BitmapFactory.Options().apply{inJustDecodeBounds=true};BitmapFactory.decodeFile(temp.path,bounds)
        require(bounds.outWidth in 1..4096&&bounds.outHeight in 1..4096&&bounds.outMimeType in listOf("image/png","image/jpeg"))
        var sample=1;while(maxOf(bounds.outWidth,bounds.outHeight)/sample>384)sample*=2
        val bitmap=BitmapFactory.decodeFile(temp.path,BitmapFactory.Options().apply{inSampleSize=sample})?:error("Invalid image")
        var visible=true
        if(bitmap.hasAlpha()){visible=false;outer@for(y in 0 until bitmap.height)for(x in 0 until bitmap.width)if(android.graphics.Color.alpha(bitmap.getPixel(x,y))>=128){visible=true;break@outer}}
        if(!visible){bitmap.recycle();error("Empty image")}
        val id="guest-"+UUID.randomUUID().toString().replace("-","")
        val dest=File(filesDir,"$id.png");final=dest
        try{dest.outputStream().use{require(bitmap.compress(Bitmap.CompressFormat.PNG,100,it))}}finally{bitmap.recycle()}
        synchronized(guestPattern){
            val p=prefs();val ids=p.getStringSet("guests-v2",emptySet()).orEmpty().filter{guestPattern.matches(it)&&File(filesDir,"$it.png").isFile}.toMutableSet()
            require(ids.size<12);ids.add(id)
            require(p.edit().putStringSet("guests-v2",ids).putString("guest-name-$id",ownerName(name)).putString("companion-v2",id).commit())
            committed=true
        }
    }finally{temp.delete();if(!committed)final?.delete()}
}
fun Context.removeGuest(id:String){
    if(!guestPattern.matches(id))return
    synchronized(guestPattern){
        val p=prefs();val ids=p.getStringSet("guests-v2",emptySet()).orEmpty().toMutableSet();ids.remove(id)
        val e=p.edit().putStringSet("guests-v2",ids).remove("guest-name-$id")
        if(p.getString("companion-v2","luna")==id)e.putString("companion-v2","luna")
        e.apply();File(filesDir,"$id.png").delete()
    }
}
