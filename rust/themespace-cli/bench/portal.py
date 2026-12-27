# Says whether the computer is light (2) or dark (1); the file says which.
import sys,gi
from gi.repository import Gio,GLib
F=sys.argv[1]; now=lambda:int(open(F).read()); last=[now()]
R="""<node><interface name='org.freedesktop.host.portal.Registry'><method name='Register'><arg type='s' direction='in'/><arg type='a{sv}' direction='in'/></method></interface></node>"""
X="""<node><interface name='org.freedesktop.portal.Settings'><method name='Read'><arg type='s' direction='in'/><arg type='s' direction='in'/><arg type='v' direction='out'/></method><method name='ReadOne'><arg type='s' direction='in'/><arg type='s' direction='in'/><arg type='v' direction='out'/></method><method name='ReadAll'><arg type='as' direction='in'/><arg type='a{sa{sv}}' direction='out'/></method><signal name='SettingChanged'><arg type='s'/><arg type='s'/><arg type='v'/></signal><property name='version' type='u' access='read'/></interface></node>"""
A='org.freedesktop.appearance'
def call(c,s,p,i,m,a,inv):
    print(m,a.unpack(),flush=True)
    v=GLib.Variant('u',now())
    if m=='ReadAll': inv.return_value(GLib.Variant('(a{sa{sv}})',({A:{'color-scheme':v}},))); return
    if a.unpack()!=(A,'color-scheme'): inv.return_dbus_error('org.freedesktop.portal.Error.NotFound','no'); return
    inv.return_value(GLib.Variant('(v)',(GLib.Variant('v',v) if m=='Read' else v,)))
def got(c,n):
    c.register_object('/org/freedesktop/portal/desktop',Gio.DBusNodeInfo.new_for_xml(X).interfaces[0],call,lambda *a:GLib.Variant('u',2),None)
    c.register_object('/org/freedesktop/portal/desktop',Gio.DBusNodeInfo.new_for_xml(R).interfaces[0],lambda *a:a[-1].return_value(None),None,None)
    def look():
        n=now()
        if n!=last[0]:
            last[0]=n; c.emit_signal(None,'/org/freedesktop/portal/desktop','org.freedesktop.portal.Settings','SettingChanged',GLib.Variant('(ssv)',(A,'color-scheme',GLib.Variant('u',n))))
        return True
    GLib.timeout_add(100,look)
Gio.bus_own_name(Gio.BusType.SESSION,'org.freedesktop.portal.Desktop',0,got,None,lambda *a:sys.exit(3))
GLib.MainLoop().run()
