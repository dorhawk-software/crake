# A real VPN for scripts/link-e2e-test.sh: the same image is the company's
# gateway (ocserv, gateway.sh) and the person's VPN client in its container
# (the stock openconnect, with vpnc-scripts as Ubuntu installs them).
FROM ubuntu:26.04
RUN apt-get update \
 && apt-get install -y --no-install-recommends ocserv gnutls-bin openconnect vpnc-scripts iproute2 python3 \
 && rm -rf /var/lib/apt/lists/*
COPY gateway.sh /
