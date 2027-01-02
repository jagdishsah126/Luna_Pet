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
 check(companions.map{it.id}.toSet().size==6)
 check(companion("alya").name=="Alya"&&companion("mahiru").name=="Mahiru")
 check(companion("bad").id=="luna")
 check(ownerName("  मोहन & A  ")=="मोहन & A"&&ownerName("   ")=="friend")
 check(ownerName("a\u0000b")=="ab")
 check(validBirthday("02-29")&&!validBirthday("02-30")&&!validBirthday("12-00"))
 var bonded=Bond();repeat(500){bonded=bonded.event("pat",123)}
 check(bonded.friendship==12&&bonded.joy==100&&bonded.boredom==0&&bonded.last==123L)
 repeat(100){bonded=bonded.event("study",456)}
 check(bonded.energy==0&&bonded.mood=="Sleepy")
 repeat(100){bonded=bonded.event("rest",789)}
 check(bonded.energy==100&&bonded.study==100&&bonded.last==456L)
 check(localReply(companion("alya"),"Friend","study",bonded).contains("Не сдавайся"))
 check(localReply(companion("mahiru"),"Friend","study",bonded).contains("careful"))
 for(url in listOf("http://example.org/v1","https://user:pass@host/v1","https://host/v1?key=abc","https://host/v1#fragment","file:///secret","https://host/","https://host:0/v1","https://host\\evil/v1"))check(runCatching{safeEndpoint(url)}.isFailure)
 check(safeEndpoint("https://example.org/v1/chat/completions").host=="example.org")
 check(Bond().event("chat",123).chats==1)
 val repeated=Clock(0,7200000L*4+17)
 check(repeated.step(noon,0,false,false).contains(Kind.MOVIE)&&repeated.movie==17L)
 check(validChatKey("test-key")&&!validChatKey("bad\nkey")&&!validChatKey(""))
 println("PASS: six companions, profile validation, bounded mood and memories, local personalities, HTTPS transport validation")
}
