package np.com.jagdishsah.luna.play

import android.app.Notification
import android.app.PendingIntent
import android.content.Context
import android.graphics.*

private val skies = listOf(
    listOf("Good morning", "B97CAB", "FFD69A", "74496D", "432E55"),
    listOf("Good afternoon", "417CCD", "A3E9E0", "357588", "234461"),
    listOf("Good evening", "644398", "FF956E", "753F75", "382550"),
    listOf("Sweet dreams", "141737", "655AA4", "383468", "201D42")
)

fun Context.skyNotification(phase: Int, date: String?, day: Long, open: PendingIntent): Notification {
    val sky = skies[phase]
    val weekday = java.time.LocalDate.ofEpochDay(day).dayOfWeek
        .getDisplayName(java.time.format.TextStyle.FULL, java.util.Locale.ENGLISH)
    val title = date ?: "${sky[0]} ✦"
    val subtitle = if (date != null) "${sky[0]}  ·  $weekday" else "Luna is by your side"
    val scene = Bitmap.createBitmap(720, 320, Bitmap.Config.ARGB_8888)
    val canvas = Canvas(scene)
    val ink = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    ink.shader = LinearGradient(0f, 0f, 0f, 260f, color(sky[1]), color(sky[2]), Shader.TileMode.CLAMP)
    canvas.drawPaint(ink)
    ink.shader = null
    val sunX = listOf(207f, 300f, 492f, 485f)[phase]
    ink.color = color("FFF1C1")
    for (radius in listOf(76f, 57f, 37f)) {
        ink.alpha = if (radius == 37f) 255 else 38
        canvas.drawCircle(sunX, 88f, radius, ink)
    }
    val random = kotlin.random.Random(day)
    if (phase >= 2) repeat(52) {
        val x = random.nextFloat()*720
        val y = random.nextFloat()*155
        val size = random.nextFloat()*3+1
        canvas.drawOval(x-1,y-size,x+1,y+size,ink)
        canvas.drawOval(x-size,y-1,x+size,y+1,ink)
    }
    fun ridge(x: Float, y: Float, width: Float) {
        ink.color = color(sky[3])
        canvas.drawPath(Path().apply {
            moveTo(x-width,280f); lineTo(x,y); lineTo(x+width,280f); close()
        }, ink)
        ink.color = color("FFE6F4")
        canvas.drawPath(Path().apply {
            moveTo(x,y); lineTo(x+width*.25f,y+(280-y)*.25f)
            lineTo(x+7,y+18); lineTo(x-6,y+28); lineTo(x-13,y+20)
            lineTo(x-width*.25f,y+(280-y)*.25f); close()
        },ink)
    }
    ridge(65f,91f,230f)
    ridge(250f,160f,210f)
    ridge(628f,106f,225f)
    ink.color = color(sky[4])
    canvas.drawOval(-200f,226f,920f,470f,ink)
    repeat(48) {
        val x = random.nextFloat()*720
        val y = random.nextFloat()*61+252
        ink.color = color(if (it%2 == 0) "FFA7CF" else "FFE6AC")
        canvas.drawOval(x-4,y-2,x+4,y+2,ink)
    }
    val x = if (phase == 3) 2*96 else 0
    canvas.drawBitmap(Art.get(this), Rect(x,0,x+96,104), Rect(270,76,450,271), ink)
    return Notification.Builder(this,"fox")
        .setSmallIcon(applicationInfo.icon)
        .setLargeIcon(BitmapFactory.decodeResource(resources,applicationInfo.icon))
        .setColor(color(sky[3])).setShowWhen(false)
        .setContentTitle(title).setContentText(subtitle)
        .setStyle(Notification.BigPictureStyle().bigPicture(scene).setSummaryText(subtitle))
        .setOnlyAlertOnce(true).setContentIntent(open).setOngoing(true).build()
}
