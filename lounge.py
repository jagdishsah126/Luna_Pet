"""Luna Linux 2. Open only while the companion lounge is in use."""
import datetime
import http.client
import json
import os
import re
import secrets
import subprocess
import sys
import tempfile
import threading
from pathlib import Path
from urllib.parse import urlsplit

import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
from gi.repository import Gdk, GdkPixbuf, GLib, Gtk

CAST = [
    ("Luna", "Himalayan fox", "Curious and gentle. Collects small discoveries by the lake."),
    ("Pipal", "Red panda", "Playful explorer. Loves snacks and short challenges."),
    ("Tara", "Moon rabbit", "Patient reader. Offers one quiet step at a time."),
    ("Kalo", "Midnight cat", "Dry humour, short replies and a soft spot for night owls."),
    ("Guest", "Your portrait", "A warm friend who celebrates small victories."),
    ("Alya", "Private anime companion", "Reserved, witty and competitive; quietly encouraging when you study."),
    ("Mahiru", "Private anime companion", "Warm, considerate and practical; encourages a healthy routine and steady progress."),
]
PRIVATE_ASSETS = {5: "private-alya.png", 6: "private-mahiru.png"}
PRESETS = {
    "Offline": "",
    "OpenAI": "https://api.openai.com/v1/chat/completions",
    "Gemini": "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions",
    "Anthropic": "https://api.anthropic.com/v1/messages",
    "Ollama": "http://127.0.0.1:11434/v1/chat/completions",
    "Custom · OpenAI compatible": "",
}


def atomic(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        f.write(data)
    os.replace(f.name, path)


def read_profile(folder):
    try:
        values = (folder / "profile-v2").read_text().splitlines()
        name, date, who, guest = (values + [""] * 4)[:4]
        return name, date, int(who) if who in list("0123456") else 0, guest if re.fullmatch("[0-9a-f]{16}", guest) else ""
    except (OSError, UnicodeError):
        return "Jagdish", "", 0, ""


def memory(folder, who):
    try:
        data = (folder / f"memory-{who}").read_text().split()
        if len(data) == 37:
            return [int(n) for n in data[:-1]], data[-1]
    except (ValueError, OSError, UnicodeError):
        pass
    return [0]*6 + [78, 68, 60, 10] + [0]*26, "Content"


def profile_bytes(name, date, who, guest):
    name = " ".join(name.split())[:32] or "friend"
    if date:
        if not re.fullmatch(r"[0-9]{2}-[0-9]{2}", date):
            raise ValueError()
        datetime.date.fromisoformat("2000-" + date)
    return f"{name}\n{date}\n{who}\n{guest}\n".encode()


def portrait(path):
    pix = GdkPixbuf.Pixbuf
    fmt, w, h = pix.get_file_info(str(path))
    if not fmt or fmt.get_name() != "png" or not 1 <= max(w,h) <= 4096:
        raise ValueError()
    if (w,h) == (1152,1716):
        sheet = pix.new_from_file(str(path))
    else:
        pic = pix.new_from_file_at_scale(str(path), 132, 144, True)
        sheet = pix.new(GdkPixbuf.Colorspace.RGB, True, 8, 1152, 1716)
        sheet.fill(0)
        w, h = pic.get_width(), pic.get_height()
        for i in range(88):
            frame = pic.flip(True) if i//8 == 2 else pic
            bounce = (0, 3, 5, 3)[i%4] if i//8 in (1,2,3,4) else 0
            frame.copy_area(0, 0, w, h, sheet, i%8*144+(144-w)//2, i//8*156+149-h-bounce)
    if sheet.get_has_alpha():
        pixels = sheet.get_pixels()
        stride = sheet.get_rowstride()
        # Empty frames would leave the pet without a clickable region.
        for i in range(88):
            start = (i//8*156)*stride + i%8*144*4 + 3
            if not any(max(pixels[a:a+144*4:4]) >= 160
                       for a in range(start, start+156*stride, stride)):
                raise ValueError()
    return sheet.save_to_bufferv("png", [], [])[1]


def validate(url, model, key):
    if any(c.isspace() for c in url) or not url.isascii() or not model or not key.isascii():
        raise ValueError()
    u = urlsplit(url)
    local = u.hostname in ("localhost", "127.0.0.1", "::1")
    if (not u.hostname or u.username is not None or u.query or u.fragment or
            not u.path.startswith("/") or "\\" in url or
            not (u.scheme == "https" or (local and u.scheme == "http")) or
            (not local and not key) or any(ord(c)<33 or ord(c)>126 for c in key)):
        raise ValueError()
    if u.port == 0:
        raise ValueError()
    return u


def ask(provider, url, model, key, who, mood, history, message):
    u = validate(url, model, key)
    name, species, traits = CAST[who]
    prompt = (f"You are {name}, a {species} desktop companion. {traits} Mood: {mood}. "
              "Answer briefly in the user's language. You cannot view their computer or take actions."
              " Keep replies brief and optional. Never guilt the user for leaving, demand attention, or suggest prolonged engagement. Respect sleep at 22:30 Nepal time, water, focus timers and screen breaks; encourage the user to step away when appropriate. Do not claim to know their current time or reminder status.")
    messages = history[-6:] + [{"role": "user", "content": message}]
    headers = {"Content-Type": "application/json"}
    body = {"model": model, "messages": messages}
    if provider == "Anthropic":
        headers.update({"x-api-key": key, "anthropic-version": "2023-06-01"})
        body.update(system=prompt, max_tokens=320)
    else:
        if key:
            headers["Authorization"] = "Bearer " + key
        messages.insert(0, {"role": "system", "content": prompt})
    # Direct connection, default certificate validation and no redirect handling.
    cls = http.client.HTTPSConnection if u.scheme == "https" else http.client.HTTPConnection
    conn = cls(u.hostname, u.port, timeout=18)
    try:
        conn.request("POST", u.path, json.dumps(body).encode(), headers)
        res = conn.getresponse()
        if res.status != 200:
            raise ConnectionError(f"HTTP {res.status}")
        data = json.loads(res.read(262144))
        if provider == "Anthropic":
            answer = " ".join(x["text"] for x in data["content"] if x.get("type")=="text")
        else:
            answer = data["choices"][0]["message"]["content"]
        if not isinstance(answer, str) or not answer.strip():
            raise ValueError()
        return answer.replace(chr(0), "").strip()[:2000]
    finally:
        conn.close()


def offline(who, name, text, stats, mood):
    lower = text.lower()
    if any(word in lower for word in ("study", "focus", "exam", "revision")):
        return [f"One question first, {name}. We've finished {stats[3]} sessions together.",
                "Race me! Write down three facts before your tea cools.",
                "Close your notes. What can you explain in your own words?",
                "I can sit on your notes, or you can read them. Your move.",
                "Let's give one page five quiet minutes.",
                f"Come on, {name}. One problem first. I know you can solve it.",
                f"Let's take it one step at a time, {name}. An honest effort is enough."][who]
    if any(word in lower for word in ("mood", "how are", "friend", "bond")):
        return f"I'm feeling {mood.lower()}. Our friendship is at {stats[35]}/100."
    if any(word in lower for word in ("tired", "sad", "stress", "lonely")):
        return f"Let's rest here a moment, {name}. You can take one small step when you're ready."
    if any(word in lower for word in ("snack", "eat", "hungry")):
        return ["Berries by the lake?", "Momo, please!", "A crunchy carrot!", "Fish. Obviously.", "Tea?", "Tea and a small snack?", "Let us have a little snack together."][who]
    return [f"Hi {name}. Today feels like a walk by Phewa Lake.",
            f"{name}! Let's chase a spark of red across the hills.",
            f"There's room for two under this moon, {name}.",
            f"I was keeping your chair warm, {name}.", f"Good to see you, {name}.",
            f"Hmph. You finally came back, {name}. Ready to focus?",
            f"Welcome back, {name}. How was your day?"][who]


def label(text="", style=None):
    w = Gtk.Label(label=text, xalign=0)
    w.set_line_wrap(True)
    w.set_max_width_chars(56)
    if style:
        w.get_style_context().add_class(style)
    return w


def entry(hint, limit=128):
    w = Gtk.Entry()
    w.set_placeholder_text(hint)
    w.set_max_length(limit)
    return w


def add(box, *widgets):
    for w in widgets:
        box.pack_start(w, False, False, 0)


def row(*widgets):
    box = Gtk.Box(spacing=10)
    add(box, *widgets)
    return box


def button(text, callback):
    btn = Gtk.Button(label=text)
    btn.connect("clicked", callback)
    return btn


class Lounge(Gtk.Window):
    def __init__(self, folder):
        super().__init__(title="Luna · Companion lounge")
        self.folder = folder
        self.set_default_size(520, 570)
        self.set_position(Gtk.WindowPosition.CENTER)
        self.set_border_width(16)
        self.connect("destroy", lambda *_: Gtk.main_quit() if Gtk.main_level() else None)
        css = Gtk.CssProvider()
        css.load_from_data(b"""
          window {background: #1c1a30;} label {color: #eeeafa;}
          notebook, notebook header, textview text {background: #27243e; color: #fff4e8;}
          notebook tab:checked {box-shadow: inset 0 -3px #ffb790;}
          button, entry, combobox button {background: #383350; color: #fffaff; border: 1px solid #635a7f;
            border-radius: 8px; padding: 6px;}
          button:hover {background: #50486e;} button.suggested-action {background: #584391;}
          .title {font-size: 19px; font-weight: bold; color: #ffc692;}
          .small {font-size: 12px; color: #d6ccec;}
          progressbar progress {background: #94e2c5;} progressbar trough {background: #413858;}
        """)
        Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), css, 700)
        self.tabs = Gtk.Notebook()
        self.add(self.tabs)
        self.name, birthday, self.who, self.guest = read_profile(folder)
        self.history = []
        self.busy = False
        self.pending = None
        self.private_pending = {}
        page = self.page("Companions")
        self.selector = Gtk.ComboBoxText()
        for name, species, _ in CAST:
            self.selector.append_text(f"{name}   ·   {species}")
        self.selector.set_active(self.who)
        self.selector.connect("changed", self.preview)
        self.icon = Gtk.Image()
        self.traits = label()
        self.stats = label("", "small")
        self.note = label("", "small")
        self.meters = Gtk.Grid(column_spacing=10, row_spacing=4)
        self.bars = []
        for i, title in enumerate(("Friendship", "Energy", "Joy", "Curiosity", "Boredom")):
            bar = Gtk.ProgressBar(hexpand=True, show_text=True)
            self.meters.attach(label(title),0,i,1,1)
            self.meters.attach(bar,1,i,1,1)
            self.bars.append(bar)
        self.nickname, self.birthday = entry("Your name",32), entry("MM-DD",5)
        self.nickname.set_text(self.name)
        self.birthday.set_text(birthday)
        self.birthday.set_width_chars(9)
        self.apply = button("Save & switch", self.save)
        self.apply.get_style_context().add_class("suggested-action")
        summary = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=7)
        self.heading = label("", "title")
        add(summary, self.heading, self.traits)
        add(page, row(self.selector, button("Import PNG…", self.import_png)),
            row(self.icon,summary), self.meters, self.stats,
            label("Your name and optional birthday (MM-DD)", "small"),
            row(self.nickname,self.birthday), self.apply, self.note)
        page = self.page("Chat")
        self.chat_title = label("", "title")
        self.transcript = Gtk.TextView(editable=False, cursor_visible=False,
            wrap_mode=Gtk.WrapMode.WORD_CHAR, left_margin=10, right_margin=10, pixels_above_lines=4)
        scroll = Gtk.ScrolledWindow()
        scroll.set_min_content_height(150)
        scroll.set_policy(Gtk.PolicyType.NEVER,Gtk.PolicyType.AUTOMATIC)
        scroll.add(self.transcript)
        self.message = entry("Ask me about my mood or studying…", 1600)
        self.message.connect("activate", self.send)
        self.send_button = button("Send", self.send)
        self.clear_button = button("Clear chat",self.clear)
        self.speak = Gtk.CheckButton(label="Read replies aloud with eSpeak")
        self.status = label("", "small")
        add(page, self.chat_title)
        page.pack_start(scroll, True, True, 0)
        add(page, self.speak, self.message, row(self.send_button,self.clear_button),self.status)
        page = self.page("Connection")
        self.provider = Gtk.ComboBoxText()
        for provider in PRESETS:
            self.provider.append_text(provider)
        self.url = entry("Full HTTPS chat completions URL", 512)
        self.model = entry("Exact model ID")
        self.key = entry("Session API key", 4096)
        self.key.set_visibility(False)
        self.key.set_input_purpose(Gtk.InputPurpose.PASSWORD)
        self.provider.connect("changed", self.change_provider)
        self.url.connect("changed", self.change_url)
        self.model.connect("changed", self.clear)
        self.key.connect("changed", self.clear)
        add(page, label("Talk on your terms", "title"),self.provider,
            label("Endpoint", "small"), self.url,label("Model", "small"),self.model,
            label("API key · optional for local models", "small"),self.key,
            button("Disconnect & forget key", lambda *_: self.provider.set_active(0)),
            label("Only Send contacts the chosen server. It receives this message, the last three exchanges, character traits and mood. Provider fees and retention may apply.", "small"),
            label("Choose a trusted URL before entering the key. The key and conversation stay in this window's memory. Changing the endpoint clears both. Closing the lounge returns to offline mode.", "small"))
        self.provider.set_active(0)
        self.preview()
        GLib.timeout_add_seconds(3, self.refresh)

    def page(self, title):
        page = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=9, margin=14)
        self.tabs.append_page(page, Gtk.Label(label=title))
        return page

    def refresh(self):
        i = self.selector.get_active()
        if not 0 <= i < len(CAST):
            return True
        stats, mood = memory(self.folder, i)
        self.heading.set_text(f"{CAST[i][0]}  •  {mood}")
        for bar, value in zip(self.bars, [stats[35]]+stats[6:10]):
            bar.set_fraction(value/100)
            bar.set_text(f"{value}/100")
        hours = stats[11:35]
        habit = f"Usual study hour {hours.index(max(hours)):02d}:00" if max(hours)>=2 else "Learning study hours"
        try:
            last = datetime.datetime.fromtimestamp(stats[10]).strftime("%b %d, %H:%M") if stats[10] else "First meeting"
        except (ValueError, OSError, OverflowError):
            last = "Unknown"
        self.stats.set_text(f"{stats[0]} pats  ·  {stats[1]} snacks  ·  {stats[2]} games  ·  {stats[3]} study sessions  ·  {stats[4]} finds\n{habit}   /   {last}")
        return True

    def preview(self, *_):
        i = self.selector.get_active()
        if not 0 <= i < len(CAST):
            return
        self.traits.set_text(CAST[i][2])
        self.traits.set_max_width_chars(30)
        if i == 4:
            path = self.folder / f"guest-{self.guest}.png"
        elif i in PRIVATE_ASSETS:
            path = self.folder / PRIVATE_ASSETS[i]
        else:
            path = Path(__file__).with_name(("luna" if not i else CAST[i][0])+".png")
        self.icon.clear()
        try:
            pending = self.pending if i == 4 else self.private_pending.get(i)
            if pending:
                loader = GdkPixbuf.PixbufLoader.new_with_type("png")
                loader.set_size(704, 1056)
                loader.write(pending)
                loader.close()
                pic = loader.get_pixbuf()
            else:
                pic = GdkPixbuf.Pixbuf.new_from_file_at_scale(str(path),704,1056,False)
            self.icon.set_from_pixbuf(pic.new_subpixbuf(0,0,88,96))
        except GLib.Error:
            self.icon.set_from_icon_name("image-missing", Gtk.IconSize.DIALOG)
        if i in PRIVATE_ASSETS and not path.is_file() and i not in self.private_pending:
            self.note.set_text("Private character: select Import PNG to add your own artwork, then Save & switch.")
        else:
            self.note.set_text("Changes apply after Save. Active study and chase sessions finish first.")
        self.refresh()

    def import_png(self, *_):
        dialog = Gtk.FileChooserDialog(title="Choose portrait or 1152 × 1716 sheet",
            transient_for=self,action=Gtk.FileChooserAction.OPEN)
        dialog.add_buttons("Cancel", Gtk.ResponseType.CANCEL, "Import", Gtk.ResponseType.OK)
        try:
            if dialog.run() == Gtk.ResponseType.OK:
                data = portrait(dialog.get_filename())
                i = self.selector.get_active()
                if i in PRIVATE_ASSETS:
                    self.private_pending[i] = data
                else:
                    self.pending = data
                    self.selector.set_active(4)
                self.preview()
        except (ValueError, GLib.Error, OSError, TypeError):
            self.note.set_text("Choose a visible PNG, at most 4096 pixels per side.")
        finally:
            dialog.destroy()

    def save(self, *_):
        i = self.selector.get_active()
        if not 0 <= i < len(CAST):
            return
        if i in PRIVATE_ASSETS and i not in self.private_pending and not (self.folder / PRIVATE_ASSETS[i]).is_file():
            self.note.set_text("Import your own PNG for this private character first.")
            return
        token = secrets.token_hex(8) if i==4 and self.pending else self.guest
        if i == 4 and not token:
            self.note.set_text("Import your own PNG first.")
            return
        try:
            data = profile_bytes(self.nickname.get_text(),self.birthday.get_text().strip(),i,token)
            if i==4 and self.pending:
                atomic(self.folder / f"guest-{token}.png", self.pending)
            elif i in PRIVATE_ASSETS and i in self.private_pending:
                atomic(self.folder / PRIVATE_ASSETS[i], self.private_pending[i])
            atomic(self.folder / "profile-v2",data)
        except ValueError:
            self.note.set_text("Use a valid MM-DD birthday or leave it empty.")
            return
        except OSError:
            self.note.set_text("Cannot save. Check your configuration folder.")
            return
        self.name, date, self.who, self.guest = read_profile(self.folder)
        self.nickname.set_text(self.name)
        if i==4:
            self.pending = None
        self.private_pending.pop(i, None)
        self.message.set_text("")
        self.clear()
        self.note.set_text(f"Happy birthday, {self.name}!" if date==datetime.date.today().strftime("%m-%d")
                           else "Saved. Character switches wait for study or chase to finish.")

    def change_provider(self, *_):
        provider = self.provider.get_active_text()
        self.url.set_text(PRESETS[provider])
        self.url.set_editable(provider.startswith("Custom"))
        self.model.set_text("")
        self.key.set_text("")
        for field in (self.url,self.model,self.key):
            field.set_sensitive(provider!="Offline")
        self.clear()

    def change_url(self, *_):
        self.key.set_text("")
        self.clear()

    def clear(self, *_):
        if self.busy:
            return
        self.history.clear()
        self.transcript.get_buffer().set_text("")
        provider = self.provider.get_active_text()
        self.chat_title.set_text(f"{CAST[self.who][0]}   /   {provider.split(' · ')[0]}")
        try:
            host = urlsplit(self.url.get_text()).hostname or "your endpoint"
        except ValueError:
            host = "invalid endpoint"
        self.status.set_text("Local keyword replies. Choose Connection for a model." if provider=="Offline"
                             else "Send to " + host)

    def append(self, speaker, text):
        buf = self.transcript.get_buffer()
        buf.insert(buf.get_end_iter(), f"{speaker}   ·   {text}\n\n")
        self.transcript.scroll_to_iter(buf.get_end_iter(),0,False,0,0)

    def send(self, *_):
        text = self.message.get_text().strip()
        if self.busy or not text:
            return
        provider = self.provider.get_active_text()
        settings = (self.url.get_text().strip(),self.model.get_text().strip(),self.key.get_text().strip())
        if provider != "Offline":
            try:
                validate(*settings)
            except ValueError:
                self.status.set_text("Check the HTTPS endpoint, model and key in Connection.")
                return
        self.append(self.name, text)
        self.message.set_text("")
        stats, mood = memory(self.folder, self.who)
        local = offline(self.who,self.name,text,stats,mood)
        if provider == "Offline":
            self.done(text,local,"Offline reply")
            return
        self.busy = True
        self.tabs.get_nth_page(2).set_sensitive(False)
        self.apply.set_sensitive(False)
        self.send_button.set_sensitive(False)
        self.clear_button.set_sensitive(False)
        self.status.set_text("Waiting for " + provider + "…")
        args = (provider,*settings,self.who,mood,list(self.history),text)

        def worker():
            try:
                answer = ask(*args)
                status = provider + " reply"
            except Exception as exc:
                answer = local
                code = str(exc) if isinstance(exc,ConnectionError) and re.fullmatch(r"HTTP [0-9]{3}",str(exc)) else "Unavailable"
                status = code + " · offline fallback. Check your model, connection and key."
            GLib.idle_add(self.done,text,answer,status)
        threading.Thread(target=worker,daemon=True).start()

    def done(self, text, answer, status):
        self.busy = False
        self.tabs.get_nth_page(2).set_sensitive(True)
        self.apply.set_sensitive(True)
        self.send_button.set_sensitive(True)
        self.clear_button.set_sensitive(True)
        self.append(CAST[self.who][0],answer)
        if status.endswith(" reply") and status!="Offline reply":
            self.history = (self.history + [{"role":"user","content":text},
                                            {"role":"assistant","content":answer}])[-6:]
        self.status.set_text(status)
        try:
            (self.folder / f"chat-{self.who}").touch(mode=0o600)
            if self.speak.get_active():
                threading.Thread(target=say, args=(answer,), daemon=True).start()
        except OSError:
            self.status.set_text(status + " · could not update memory")
        return False


def say(answer):
    try:
        subprocess.run(["/usr/bin/espeak-ng","--stdin"], input=answer[:600].encode(),
                       timeout=55, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except (OSError, subprocess.TimeoutExpired):
        pass


if __name__ == "__main__":
    os.umask(0o077)
    window = Lounge(Path(sys.argv[1]))
    window.show_all()
    Gtk.main()
