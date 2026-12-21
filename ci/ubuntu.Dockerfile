# ci/build-deb supplies the pinned Ubuntu image and prepared control file.
ARG BASE
FROM ${BASE}
ARG UID
ARG GID
COPY control /tmp/deps/control
RUN cd /tmp/deps \
 && export DEBIAN_FRONTEND=noninteractive \
 && apt-get update --error-on=any \
 && apt-get install -y --no-install-recommends build-essential devscripts equivs lintian \
 && mk-build-deps --install --remove --tool 'apt-get -y --no-install-recommends' control \
 && dpkg-checkbuilddeps control \
 && rm -rf /tmp/deps /var/lib/apt/lists/* \
 && userdel -r ubuntu \
 && groupadd -o -g "$GID" builder \
 && useradd -m -o -u "$UID" -g "$GID" builder
# Noble provides versioned Cargo and rustc alongside its older compiler.
ENV PATH=/usr/lib/rust-1.91/bin:$PATH
USER builder
RUN rustc --version && cargo --version
