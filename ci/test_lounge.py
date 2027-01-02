"""Run in Xvfb for GTK tests. Transport tests use only a local fake server."""
import sys
import datetime
import json
import threading
import tempfile
import unittest
import time
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
import lounge as ui


class Replies(BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["content-length"])))
        self.server.received.append((self.path, self.headers, body))
        if self.path == "/redirect":
            self.send_response(302)
            self.send_header("Location", "/unexpected")
            self.end_headers()
            return
        self.send_response(200)
        self.end_headers()
        self.wfile.write(json.dumps({"content":[{"type":"text","text":"Hello Tara"}],
            "choices":[{"message":{"content":"Hello Luna"}}]}).encode())


class Transport(unittest.TestCase):
    def test_rules(self):
        for url in ("http://example.org/test","https://a:b@host/v1","https://host/v1?key=x",
                    "file:///etc/passwd","http://localhost.example.org/v1","https://host/v1#test"):
            with self.assertRaises(ValueError):
                ui.validate(url,"model","demo")
        with self.assertRaises(ValueError):
            ui.validate("https://host/v1","model","")
        with self.assertRaises(ValueError):
            ui.validate("https://host/v1","model","line\nbreak")
        for key,value in ui.PRESETS.items():
            if value:
                ui.validate(value,"model","example")
        with self.assertRaises(ValueError):
            ui.profile_bytes("User","02-30",0,"")
        self.assertEqual(ui.profile_bytes("  मोहन & A \n","02-29",1,"").decode().splitlines()[0],"मोहन & A")
        self.assertEqual(ui.profile_bytes(" ","",1,"").decode().splitlines()[0],"friend")

    def test_private_companions(self):
        with tempfile.TemporaryDirectory() as root:
            folder = Path(root)
            for i in (5, 6):
                (folder / "profile-v2").write_bytes(ui.profile_bytes("Jagdish", "", i, ""))
                self.assertEqual(ui.read_profile(folder)[2], i)
                stats, mood = ui.memory(folder, i)
                for message in ("study", "hungry", "hello", "mood"):
                    self.assertTrue(ui.offline(i, "Jagdish", message, stats, mood))
            self.assertNotEqual(ui.offline(5, "Jagdish", "study", stats, mood),
                                ui.offline(6, "Jagdish", "study", stats, mood))

    def test_protocols(self):
        with HTTPServer(("127.0.0.1",0),Replies) as server:
            server.received=[]
            threading.Thread(target=server.serve_forever, daemon=True).start()
            try:
                base=f"http://127.0.0.1:{server.server_port}"
                args=("sample","dummy",0,"Content",[{"role":"user","content":str(i)} for i in range(12)],"Hi")
                self.assertEqual(ui.ask("OpenAI",base+"/chat",*args),"Hello Luna")
                _,headers,body=server.received[-1]
                self.assertEqual(headers["Authorization"],"Bearer dummy")
                self.assertEqual(len(body["messages"]),8)
                self.assertNotIn("dummy",json.dumps(body))
                self.assertEqual(ui.ask("Anthropic",base+"/messages",*args),"Hello Tara")
                _,headers,body=server.received[-1]
                self.assertEqual(headers["x-api-key"],"dummy")
                self.assertIn("system",body)
                with self.assertRaises(ConnectionError):
                    ui.ask("Custom",base+"/redirect",*args)
                self.assertEqual(len(server.received),3)
            finally:
                server.shutdown()


@unittest.skipUnless(ui.Gdk.Screen.get_default(),"GTK tests need Xvfb")
class Desktop(unittest.TestCase):
    def test_gallery(self):
        with tempfile.TemporaryDirectory() as root:
            folder=Path(root)
            win=ui.Lounge(folder)
            win.show_all()
            for i in range(4):
                win.selector.set_active(i)
                self.assertIsNotNone(win.icon.get_pixbuf())
                win.nickname.set_text("सागर <A&B>")
                win.birthday.set_text(datetime.date.today().strftime("%m-%d"))
                win.save()
                self.assertIn("Happy birthday",win.note.get_text())
                self.assertEqual(ui.read_profile(folder)[2],i)
                win.message.set_text("study")
                win.send()
                self.assertTrue((folder/f"chat-{i}").exists())
                self.assertEqual(win.status.get_text(),"Offline reply")
            win.pending=ui.portrait(Path(__file__).resolve().parents[1]/"icon.png")
            win.selector.set_active(4)
            win.save()
            self.assertTrue((folder/f"guest-{win.guest}.png").exists())
            for i in (5, 6):
                win.selector.set_active(i)
                self.assertIn("Private character", win.note.get_text())
                win.save()
                self.assertIn("Import your own PNG", win.note.get_text())
                self.assertEqual(ui.read_profile(folder)[2], i - 1)
                win.private_pending[i] = ui.portrait(Path(__file__).resolve().parents[1]/"icon.png")
                win.preview()
                self.assertIsNotNone(win.icon.get_pixbuf())
                win.save()
                self.assertTrue((folder/ui.PRIVATE_ASSETS[i]).exists())
                self.assertEqual(ui.read_profile(folder)[2], i)
                win.message.set_text("study")
                win.send()
                self.assertTrue((folder/f"chat-{i}").exists())
                self.assertEqual(win.status.get_text(),"Offline reply")
            self.assertTrue((folder/ui.PRIVATE_ASSETS[5]).exists())
            self.assertTrue((folder/ui.PRIVATE_ASSETS[6]).exists())
            win.provider.set_active(1)
            win.key.set_text("dummy-api-key")
            win.model.set_text("fake")
            win.provider.set_active(5)
            self.assertEqual(win.key.get_text(),"")
            win.url.set_text("http://127.0.0.1:1/chat")
            win.model.set_text("fake")
            win.message.set_text("hello")
            win.send()
            until=time.monotonic()+4
            while win.busy and time.monotonic()<until:
                ui.GLib.MainContext.default().iteration(False)
                time.sleep(.01)
            self.assertIn("offline fallback",win.status.get_text())
            self.assertNotIn("dummy-api-key",(folder/"profile-v2").read_text())
            win.destroy()


if __name__=="__main__":
    unittest.main(verbosity=2)
