# Prepare the test tools and the Debian dependencies of the two packages.
# The signer and the client then run separately, without network access.
ARG BASE=debian:trixie
FROM ${BASE}
RUN apt-get update --error-on=any \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      apt-utils gpg gpg-agent libseat1 libxkbcommon0 systemd-standalone-sysusers \
 && rm -rf /var/lib/apt/lists/* /etc/apt/sources.list.d/*.sources
