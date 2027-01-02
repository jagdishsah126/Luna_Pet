package np.com.jagdishsah.luna.play

import android.text.InputFilter
import android.text.InputType
import android.view.View
import android.widget.*
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.util.concurrent.Executors
import java.util.concurrent.Future
import java.util.concurrent.atomic.AtomicBoolean

/** Session-only foreground conversation. No telemetry or implicit requests. */
private class Request{
    val cancelled=AtomicBoolean(false)
    @Volatile var connection:HttpURLConnection?=null
    fun cancel(){cancelled.set(true);connection?.disconnect()}
    fun ask(provider:ChatProvider,endpoint:String,key:String,model:String,who:Companion,mood:String,
            history:List<Pair<String,String>>,message:String):String{
        val uri=safeEndpoint(endpoint)
        require(validChatKey(key)&&model.isNotBlank()&&model.length<=128&&message.length<=1600)
        val prompt="You are ${who.name}, a ${who.description} mobile companion. Mood: $mood. Reply briefly in the user's language. You cannot inspect their device, access private data or take actions. Do not claim to be the real fictional character. Keep replies brief and optional. Never guilt the user for leaving, demand attention, or suggest prolonged engagement. Respect sleep at 22:30 Nepal time, water, focus timers and screen breaks; encourage the user to step away when appropriate. Do not claim to know their current time or reminder status."
        val msgs=JSONArray()
        if(!provider.anthropic)msgs.put(JSONObject().put("role","system").put("content",prompt))
        history.takeLast(6).forEach{(role,content)->msgs.put(JSONObject().put("role",role).put("content",content))}
        msgs.put(JSONObject().put("role","user").put("content",message))
        val body=JSONObject().put("model",model).put("messages",msgs)
        if(provider.anthropic)body.put("system",prompt).put("max_tokens",320)
        else body.put(if(provider.openAi)"max_completion_tokens" else "max_tokens",320)
        if(cancelled.get())throw InterruptedException()
        val c=uri.toURL().openConnection() as HttpURLConnection
        connection=c
        if(cancelled.get()){c.disconnect();throw InterruptedException()}
        try{
            c.requestMethod="POST";c.instanceFollowRedirects=false;c.connectTimeout=12000;c.readTimeout=15000
            c.doOutput=true;c.setRequestProperty("Content-Type","application/json")
            if(provider.anthropic){c.setRequestProperty("x-api-key",key);c.setRequestProperty("anthropic-version","2023-06-01")}
            else c.setRequestProperty("Authorization","Bearer $key")
            val bytes=body.toString().toByteArray(Charsets.UTF_8)
            c.setFixedLengthStreamingMode(bytes.size);c.outputStream.use{it.write(bytes)}
            if(c.responseCode !in 200..299)throw IllegalStateException("HTTP ${c.responseCode}")
            val payload=c.inputStream.use{input->
                val out=java.io.ByteArrayOutputStream()
                val buf=ByteArray(4096)
                while(true){if(cancelled.get())throw InterruptedException();val n=input.read(buf);if(n<0)break
                    if(out.size()+n>131072)throw IllegalStateException("Response too large")
                    out.write(buf,0,n)}
                out.toString("UTF-8")
            }
            val data=JSONObject(payload)
            val answer=if(provider.anthropic){val arr=data.getJSONArray("content");(0 until arr.length()).mapNotNull{
                val item=arr.getJSONObject(it);if(item.optString("type")=="text")item.optString("text") else null}.joinToString("\n")}
            else data.getJSONArray("choices").getJSONObject(0).getJSONObject("message").optString("content")
            return answer.filterNot{it=='\u0000'}.trim().take(2000).also{require(it.isNotBlank())}
        }finally{c.disconnect();connection=null}
    }
}
class MobileChat(private val home:Home){
    private val who=home.character()
    private val history=mutableListOf<Pair<String,String>>()
    private val transcript=mutableListOf<String>()
    private val worker=Executors.newSingleThreadExecutor()
    private var pending:Future<*>?=null
    private var request:Request?=null
    private var generation=0
    private var busy=false
    var closed=false;private set
    private var provider=0
    private var tts:android.speech.tts.TextToSpeech?=null
    private var ttsReady=false
    private lateinit var speak:CheckBox
    private lateinit var selector:Spinner
    private lateinit var endpoint:EditText
    private lateinit var model:EditText
    private lateinit var key:EditText
    private lateinit var input:EditText
    private lateinit var conversation:TextView
    private lateinit var status:TextView
    private lateinit var send:Button
    private lateinit var cancel:Button
    private fun edit(hintText:String,max:Int,secret:Boolean=false):EditText=EditText(home).apply{
        hint=hintText;setSingleLine(true);setTextColor(color("FFF7FC"));setHintTextColor(color("D1CBE5"))
        filters=arrayOf(InputFilter.LengthFilter(max));isSaveEnabled=false
        if(secret)inputType=InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
    }
    fun show(){
        home.text("Chat with ${who.name}",24,"FFC2DA")
        home.text("Offline by default. Only pressing Send with a model selected makes a request. Your message, up to three previous exchanges, character description and mood go to the chosen server. No device activity, birthday or saved profile is sent. Requests can incur provider charges. Use only a trusted HTTPS server.")
        selector=Spinner(home).apply{adapter=ArrayAdapter(home,android.R.layout.simple_spinner_dropdown_item,chatProviders.map{it.label});isSaveEnabled=false}
        home.add(selector)
        endpoint=edit("Full HTTPS endpoint",512);model=edit("Exact model ID",128);key=edit("API key (session only)",4096,true)
        home.add(endpoint);home.add(model);home.add(key)
        conversation=home.text("",16,"FFF7FC");status=home.text("Offline keyword replies",14,"FFC2DA")
        input=edit("Write a message",1600);home.add(input)
        send=Button(home).apply{text="Send offline";isAllCaps=false;setOnClickListener{sendMessage()}}
        cancel=Button(home).apply{text="Cancel request";isAllCaps=false;isEnabled=false;setOnClickListener{cancel("Cancelled; no reply saved.")}}
        home.add(send);home.add(cancel)
        speak=CheckBox(home).apply{text="Read replies aloud (installed offline voice)";setTextColor(color("FFF7FC"));setOnCheckedChangeListener{_,enabled->
            if(enabled&&!closed&&tts==null){tts=android.speech.tts.TextToSpeech(home){result->home.h.post{
                val t=tts;if(!closed&&t!=null&&result==android.speech.tts.TextToSpeech.SUCCESS){
                    val v=t.voices?.firstOrNull{!it.isNetworkConnectionRequired&&!it.features.orEmpty().contains("notInstalled")&&it.locale.language=="en"}
                    ttsReady=v!=null&&t.setVoice(v)==android.speech.tts.TextToSpeech.SUCCESS
                    if(!ttsReady)status.text="No compatible offline English voice. Text replies still work."
                }
            }}} else if(!enabled)tts?.stop()
        }}
        home.add(speak)
        home.button("Clear conversation and forget key"){if(!busy){key.setText("");clear()}}
        home.button("Back to companions"){home.visit(3)}
        endpoint.addTextChangedListener(object:android.text.TextWatcher{
            override fun beforeTextChanged(s:CharSequence?,start:Int,count:Int,after:Int){}
            override fun onTextChanged(s:CharSequence?,start:Int,before:Int,count:Int){if(!closed&&!busy){key.setText("");clear()}}
            override fun afterTextChanged(s:android.text.Editable?){}
        })
        model.addTextChangedListener(object:android.text.TextWatcher{
            override fun beforeTextChanged(s:CharSequence?,start:Int,count:Int,after:Int){}
            override fun onTextChanged(s:CharSequence?,start:Int,before:Int,count:Int){if(!closed&&!busy)clear()}
            override fun afterTextChanged(s:android.text.Editable?){}
        })
        key.addTextChangedListener(object:android.text.TextWatcher{
            override fun beforeTextChanged(s:CharSequence?,start:Int,count:Int,after:Int){}
            override fun onTextChanged(s:CharSequence?,start:Int,before:Int,count:Int){if(!closed&&!busy)clear()}
            override fun afterTextChanged(s:android.text.Editable?){}
        })
        selector.onItemSelectedListener=object:android.widget.AdapterView.OnItemSelectedListener{
            override fun onNothingSelected(parent:AdapterView<*>?){}
            override fun onItemSelected(parent:AdapterView<*>?,v:View?,position:Int,id:Long){
                if(closed||busy)return
                provider=position;endpoint.setText(chatProviders[position].endpoint);model.setText("");key.setText("");clear();controls()
            }
        }
        controls()
    }
    private fun clear(){history.clear();transcript.clear();conversation.text="";if(!busy)status.text=if(provider==0)"Offline keyword replies" else "Choose model and key, then send explicitly."}
    private fun controls(){
        selector.isEnabled=!busy&&!closed;endpoint.isEnabled=!busy&&!closed&&provider==4
        model.isEnabled=!busy&&!closed&&provider!=0;key.isEnabled=!busy&&!closed&&provider!=0
        input.isEnabled=!busy&&!closed;send.isEnabled=!busy&&!closed;cancel.isEnabled=busy&&!closed
        send.text=if(provider==0)"Send offline" else "Send to ${chatProviders[provider].label}"
    }
    private fun readAloud(text:String){
        if(::speak.isInitialized&&speak.isChecked&&ttsReady&&!closed)tts?.speak(text.take(600),android.speech.tts.TextToSpeech.QUEUE_FLUSH,null,"luna-chat")
    }
    private fun append(speaker:String,text:String){
        transcript.add("$speaker · $text")
        if(transcript.size>12)transcript.removeAt(0)
        conversation.text=transcript.joinToString("\n\n")
    }
    private fun sendMessage(){
        if(closed||busy)return
        val message=input.text.toString().trim()
        if(message.isEmpty())return
        val current=chatProviders[provider];val chosenEndpoint=endpoint.text.toString().trim()
        val token=key.text.toString().trim();val chosenModel=model.text.toString().trim()
        if(provider==0){
            append(home.owner(),message);input.setText("")
            val reply=localReply(who,home.owner(),message,home.bond(who.id));append(who.name,reply);readAloud(reply);home.record("chat",who.id)
            return
        }
        val uri=try{safeEndpoint(chosenEndpoint).also{require(validChatKey(token)&&chosenModel.isNotBlank())}}catch(_:Exception){status.text="Enter a trusted HTTPS endpoint, exact model ID and key.";return}
        // Custom URLs are explicit and each network send is confirmed with its destination.
        android.app.AlertDialog.Builder(home).setTitle("Send to ${uri.host}?")
            .setMessage("This message and up to three previous exchanges will be sent to ${uri.host} using your account. Provider fees may apply.")
            .setNegativeButton("Cancel",null).setPositiveButton("Send"){_,_->start(current,chosenEndpoint,token,chosenModel,message)}.show()
    }
    private fun start(current:ChatProvider,url:String,token:String,chosenModel:String,message:String){
        if(closed||busy)return
        append(home.owner(),message);input.setText("");val snapshot=history.toList()
        val mood=home.bond(who.id).mood;val fallback=localReply(who,home.owner(),message,home.bond(who.id))
        busy=true;controls();status.text="Waiting for ${current.label}…";val number=++generation
        val req=Request();request=req
        home.h.postDelayed({if(!closed&&busy&&generation==number)cancel("Timed out; no reply saved.")},25000)
        pending=worker.submit{
            val answer=runCatching{req.ask(current,url,token,chosenModel,who,mood,snapshot,message)}
            home.runOnUiThread{
                if(!closed&&generation==number){
                    busy=false;request=null;pending=null;controls()
                    answer.onSuccess{reply->append(who.name,reply);readAloud(reply);history.add("user" to message);history.add("assistant" to reply)
                        while(history.size>6)history.removeAt(0)
                        status.text="${current.label} reply";home.record("chat",who.id)}
                    answer.onFailure{append(who.name,fallback);readAloud(fallback);status.text="Connection failed · offline fallback (your message was not saved remotely).";home.record("chat",who.id)}
                }
            }
        }
    }
    private fun cancel(message:String){
        generation++;request?.cancel();pending?.cancel(true);request=null;pending=null;busy=false
        if(!closed){controls();status.text=message}
    }
    fun close(){
        if(closed)return
        closed=true;cancel("Closed");worker.shutdownNow();tts?.stop();tts?.shutdown();tts=null;ttsReady=false;history.clear();transcript.clear()
        if(::key.isInitialized){key.setText("");input.setText("");conversation.text="";controls()}
    }
}
