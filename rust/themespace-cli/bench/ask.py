# In a terminal: writes down the colors it says it shows, over and over.
import sys,os,tty,time,select,re
tty.setraw(0); out=sys.argv[1]
while True:
    os.write(1,b"\x1b]11;?\x1b\\\x1b]10;?\x1b\\\x1b]4;1;?\x1b\\"); b=b"";t=time.time()
    while time.time()-t<.3:
        if select.select([0],[],[],.05)[0]: b+=os.read(0,4096)
    c=[ "#"+"".join(x[:2] for x in m.decode().split("/")) for m in re.findall(rb"rgb:([0-9a-fA-F/]+)",b)]
    open(out+".n","w").write(" ".join(c)); os.replace(out+".n",out)
