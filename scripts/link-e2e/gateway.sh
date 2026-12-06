#!/bin/sh
# The company's gateway for scripts/link-e2e-test.sh's real VPN: ocserv
# (AnyConnect) at 198.51.100.10, a self-signed certificate (the client is
# asked to trust it), alice with the password hunter2, and the company's
# server (10.50.1.14, port 8080) on the gateway itself, pushed as
# 10.50.0.0/16: only the VPN reaches it; the company's DNS on the same
# address answers server.acme.internal (any name under acme.internal).
set -e
ip link add corp type dummy; ip link set corp up; ip addr add 10.50.1.14/32 dev corp
mkdir -p /etc/ocserv
certtool --generate-privkey --outfile /etc/ocserv/key.pem --key-type=ecdsa 2>/dev/null
printf 'cn = vpn.acme.example\nexpiration_days = 3650\ntls_www_server\nsigning_key\nencryption_key\n' > /tmp/cert.cfg
certtool --generate-self-signed --load-privkey /etc/ocserv/key.pem --template /tmp/cert.cfg --outfile /etc/ocserv/cert.pem 2>/dev/null
printf 'hunter2\nhunter2\n' | ocpasswd -c /etc/ocserv/passwd alice
cat > /etc/ocserv/ocserv.conf <<C
auth = "plain[passwd=/etc/ocserv/passwd]"
tcp-port = 443
run-as-user = nobody
run-as-group = nogroup
socket-file = /run/ocserv.socket
server-cert = /etc/ocserv/cert.pem
server-key = /etc/ocserv/key.pem
isolate-workers = false
max-clients = 4
keepalive = 30
dpd = 10
try-mtu-discovery = false
cisco-client-compat = true
device = vpns
ipv4-network = 10.50.255.0/24
dns = 10.50.1.14
default-domain = acme.internal
route = 10.50.0.0/16
C
python3 -c "
import socket
s=socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(('10.50.1.14',8080)); s.listen(8)
while True:
    c,_=s.accept(); c.sendall(b'hi from inside\n'); c.close()
" &
# The company's DNS, on the same address: any name under acme.internal is
# the server; anything else, "no such name".
python3 -c "
import socket
s=socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.bind(('10.50.1.14',53))
while True:
    q,peer=s.recvfrom(512)
    i=12; labels=[]
    while q[i]: labels.append(q[i+1:i+1+q[i]].decode().lower()); i+=1+q[i]
    end=i+5; name='.'.join(labels); qtype=q[i+1:i+3]
    ours=name=='acme.internal' or name.endswith('.acme.internal')
    head=q[:2]+bytes([0x84|(q[2]&1),0x80 if ours else 0x83])+q[4:6]
    if ours and qtype==b'\\x00\\x01':
        answer=b'\\xc0\\x0c\\x00\\x01\\x00\\x01\\x00\\x00\\x00\\x3c\\x00\\x04'+bytes([10,50,1,14])
        s.sendto(head+b'\\x00\\x01\\x00\\x00\\x00\\x00'+q[12:end]+answer,peer)
    else:
        s.sendto(head+b'\\x00\\x00\\x00\\x00\\x00\\x00'+q[12:end],peer)
" &
exec ocserv -f -c /etc/ocserv/ocserv.conf
