"""Player MPRIS de mentira para os testes: não faz som. Uso: player.py NOME [tocando] [segundos de vida]"""
import sys, time, dbus, dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

name = sys.argv[1]; life = float(sys.argv[3]) if len(sys.argv) > 3 else 30
P, R, D = "org.mpris.MediaPlayer2.Player", "org.mpris.MediaPlayer2", "org.freedesktop.DBus.Properties"
TRACKS = [("Teste Um", ["Banda Muda", "Convidada"], "Silêncio", 100, "https://exemplo.invalid/1.jpg", "/com/spotify/track/aaa111"),
          ("Teste Dois", ["Banda Muda"], "Outro Silêncio", 90, "file:///tmp/capa%20dois.png", "/com/spotify/track/bbb222"),
          ("Teste Três", ["Solo Mudo"], "Terceiro", 80, "http://exemplo.invalid/3.jpg", "/x/3")]
def log(*a): print(f"{time.time() % 1000:7.2f} {name}:", *a, file=sys.stderr, flush=True)

class Player(dbus.service.Object):
    def __init__(s, bus):
        super().__init__(bus, "/org/mpris/MediaPlayer2"); s.i = 0; s.playing = len(sys.argv) > 2 and sys.argv[2] == "tocando"
        s.pos = 0; s.at = time.time(); s.vol = 0.6; s.shuffle = False; s.loop = "None"
    def now(s): return s.pos + (time.time() - s.at if s.playing else 0)
    def mark(s): s.pos, s.at = s.now(), time.time()
    def meta(s):
        t = TRACKS[s.i]
        return dbus.Dictionary({"mpris:trackid": dbus.ObjectPath(t[5]), "xesam:title": t[0], "xesam:artist": dbus.Array(t[1], "s"), "xesam:album": t[2],
            "mpris:length": dbus.Int64(t[3] * 1000000), "mpris:artUrl": t[4]}, "sv")
    def props(s): return {"PlaybackStatus": "Playing" if s.playing else "Paused", "Metadata": s.meta(), "Volume": dbus.Double(s.vol), "Shuffle": dbus.Boolean(s.shuffle),
        "LoopStatus": s.loop, "Position": dbus.Int64(int(s.now() * 1e6)), "CanSeek": True, "CanControl": True, "CanGoNext": True, "CanGoPrevious": True, "CanPlay": True, "CanPause": True}
    def tell(s, *k): p = s.props(); s.PropertiesChanged(P, {x: p[x] for x in k}, [])
    @dbus.service.method(D, "s", "a{sv}")
    def GetAll(s, i): return s.props() if i == P else {"Identity": name.title(), "DesktopEntry": name, "CanRaise": True, "CanQuit": False}
    @dbus.service.method(D, "ss", "v")
    def Get(s, i, k): return s.GetAll(i)[k]
    @dbus.service.method(D, "ssv", "")
    def Set(s, i, k, v):
        log("mudar", k, v)
        if k == "Volume": s.vol = float(v)
        if k == "Shuffle": s.shuffle = bool(v)
        if k == "LoopStatus": s.loop = str(v)
        s.tell(k)
    @dbus.service.signal(D, "sa{sv}as")
    def PropertiesChanged(s, i, c, x): pass
    @dbus.service.signal(P, "x")
    def Seeked(s, x): pass
    @dbus.service.method(P)
    def Play(s): log("tocar"); s.mark(); s.playing = True; s.tell("PlaybackStatus")
    @dbus.service.method(P)
    def Pause(s): log("pausar"); s.mark(); s.playing = False; s.tell("PlaybackStatus")
    def go(s, i): s.i = i % 3; s.pos = 0; s.at = time.time(); s.tell("Metadata")
    @dbus.service.method(P)
    def Next(s): log("próxima"); s.go(s.i + 1)
    @dbus.service.method(P)
    def Previous(s): log("anterior"); s.go(s.i - 1)
    @dbus.service.method(P, "ox")
    def SetPosition(s, t, x): log("buscar", t, x); s.pos = x / 1e6; s.at = time.time(); s.Seeked(x)
    @dbus.service.method(P, "s")
    def OpenUri(s, u): log("endereço", u); s.playing = True; s.go(2); s.tell("PlaybackStatus")
    @dbus.service.method(R)
    def Raise(s): log("veio para a frente")

DBusGMainLoop(set_as_default=True); bus = dbus.SessionBus()
owner = dbus.service.BusName("org.mpris.MediaPlayer2." + name, bus, do_not_queue=True); p = Player(bus); log("abriu")
loop = GLib.MainLoop(); GLib.timeout_add(int(life * 1000), loop.quit); loop.run(); log("fechou")
