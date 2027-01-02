package np.com.jagdishsah.luna.play
fun main(){
 for (hour in listOf(5,12,17,20,24)) {
    val edge = 86400000L - 345L*60000 + hour*3600000L
    check(nextSkyChange(edge-1) == edge)
    check(nextSkyChange(edge) > edge)
 }
 for ((minute, phase) in listOf(299 to 3,300 to 0,719 to 0,720 to 1,1019 to 1,1020 to 2,1199 to 2,1200 to 3)) {
    check(skyPhase((1440L + minute - 345) * 60000L) == phase)
 }
 fun date(utc:String) = bsDate(nepalDay(java.time.Instant.parse(utc).toEpochMilli()))
 check(date("2027-01-01T18:14:59.999Z") == "17 Poush 2083 BS")
 check(date("2027-01-01T18:15:00Z") == "18 Poush 2083 BS")
 check(date("2027-01-14T18:15:00Z") == "1 Magh 2083 BS")
 check(date("2027-04-13T18:15:00Z") == "1 Baisakh 2084 BS")
 check(date("2025-04-13T18:14:59Z") == null)
 val route=Trail(kotlin.random.Random(7))
 val zones=mutableSetOf<Pair<Int,Int>>()
 repeat(180){
    val dest=route.choose(900,1600)
    check(dest.x in 0..899&&dest.y in 0..1599)
    zones.add(dest.x/300 to dest.y*3/1600)
    var cur=Point(0,0)
    repeat(260){cur=toward(cur.x,cur.y,dest,8)}
    check(cur==dest)
 }
 check(zones.size==9)
 check(route.choose(-1,0)==Point(0,0))
 check(gazePose(1f,0f)==76&&gazePose(-1f,0f)==84)
 check(!napAt(22500000L,120000,false,true))
 check(napAt(22500000L,120000,true,true))
 check(napAt(60300000L,6000,false,true))
 println("PASS: 180 paths, all nine areas, directional gaze, low power and bedtime")
 val noon=22500000L
 val c=Clock()
 check(c.step(noon,1799999,true,false).isEmpty())
 check(c.step(noon,1,true,false)==listOf(Kind.WATER))
 check(c.step(noon,1800000,true,false)==listOf(Kind.STUDY))
 check(c.step(noon,0,false,false).isEmpty())
 check(c.movie==3600000L)
 val film=Clock(0,7199999)
 check(film.step(noon,1,true,false)==listOf(Kind.MOVIE))
 check(film.movie==0L)
 check(Kind.STUDY.secs==10&&Kind.MOVIE.secs==30)
 val t=60300000L
 val b=Clock()
 check(minute(t)==1350)
 check(b.step(t-1,0,false,false).isEmpty())
 check(b.step(t,1,false,false)==listOf(Kind.BED))
 check(b.step(t+599999,1,false,false).isEmpty())
 check(b.step(t+600000,1,false,false)==listOf(Kind.BED))
 check(night(359)&&!night(360)&&night(0)&&!night(1349))
 check(day(899999)== -1L || day(86400899999L)!=day(86400900000L))
 check((0..239).map{quote(it)}.toSet().size==240)
 check(movieApp("com.brave.browser")&&movieApp("org.videolan.vlc")&&!movieApp("org.notes"))
 check(Clock().step(noon,1800000,false,true).contains(Kind.SCROLL))
 val z=Streak()
 val ig="com.instagram.android"
 val yt="com.google.android.youtube"
 val fb="com.facebook.katana"
 check(!z.advance(1,ig))
 check(!z.advance(600001,yt))
 check(!z.advance(1200001,fb))
 check(!z.advance(1800000,fb))
 check(z.advance(1800001,fb))
 check(!z.advance(1800002,fb))
 check(!z.advance(2900000,"org.notes"))
 check(z.total==0L)
 check(!z.advance(3000000,yt))
 check(!z.advance(4799999,yt))
 z.reset()
 check(!z.advance(4800000,yt))
 check(z.total==0L)
 check(z.advance(6600000,yt))
 check(Kind.SCROLL.secs==15)
 println("PASS: cross-app streak, exact 30-minute threshold, unrelated app, lock reset, YouTube only")
 println("PASS: water, study, movie, bedtime, quotes, viewing detection and social break")
}
