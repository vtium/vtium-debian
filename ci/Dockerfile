# The image the packages build in: Debian 13 with the build dependencies
# debian/control names. ci/build-deb builds it with debian/ as its context
# and runs the build in it with no network.
#
# Rust comes from trixie-backports, because vtium needs Rust 1.88 or later
# and Debian 13 carries 1.85. Only rustc and cargo come from there; every
# other build dependency is Debian 13's own, which mk-build-deps installs
# from debian/control.
#
# The build runs as the user builder, whose ids are the caller's, so the
# files it writes into the bind-mounted output folder belong to the caller.
FROM debian:trixie

ARG UID=1000
ARG GID=1000

RUN echo 'deb http://deb.debian.org/debian trixie-backports main' \
      > /etc/apt/sources.list.d/trixie-backports.list \
 && apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      build-essential devscripts equivs lintian \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      -t trixie-backports rustc cargo

COPY control /tmp/deps/control
RUN cd /tmp/deps \
 && mk-build-deps --install --remove \
      --tool 'apt-get -y --no-install-recommends -o Debug::pkgProblemResolver=yes' control \
 && rm -rf /tmp/deps /var/lib/apt/lists/*

RUN groupadd -g "$GID" builder 2>/dev/null || true \
 && useradd -m -u "$UID" -g "$GID" builder
USER builder
