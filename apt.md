# Testing a signed APT repository

The Debian 13 rehearsal covers amd64 and the matching architecture-independent terminfo package. The trial uses disposable keys. For [release downloads](delivery.md), use the **Debian and Ubuntu** entry in the [official package signing fingerprints](https://packages.vtium.org/#signing-keys). The trial key has a different fingerprint. These commands use a local directory on a disposable system.

[The Ubuntu trials](ubuntu.md) use the same checks with a separate suite, revision, and base image.

## Run the automated check

From the packaging checkout, run the following commands with Docker as your regular user. Choose a new output directory. If you already ran this version of `ci/build-deb`, reuse its output and run only the second command.

```sh
ci/build-deb /tmp/vtium-debian-out
ci/test-apt /tmp/vtium-debian-out
```

Docker needs network access to prepare the image in `ci/apt.Dockerfile`. Both test containers then run with networking disabled. The signer generates two disposable signing keys. Both private keys stay inside that container. The client has runtime dependencies and APT tools but no compiler.

The test checks these failures before installing the original packages.

- The signer refuses a package changed after the build recorded its digest.
- The signer rejects a renamed package whose metadata disagrees with its filename.
- APT refuses a missing keyring and an incorrect fingerprint.
- APT refuses an expired index even when the signature is valid.
- With an index already in its cache, APT rejects a successor key until its fingerprint is allowed. It rejects the first key again after retirement.
- APT refuses a changed `InRelease` file.
- APT refuses a changed package even when its file size stays the same.

The client requests `vtium` by name. APT finds and installs `vtium-terminfo` through the dependency. The test runs `ci/check-runtime` and purges both packages. The check installs only required dependencies. A normal desktop installation also pulls in recommended packages such as the Mesa libraries.

## Rehearse a planned key change

The signer signs the same Release file with each key so that only the signature changes. The client first allows the original key. It adds the successor to the source's keyring, confirms that the original fingerprint still limits the source, then lists both full fingerprints after the keyring path in `Signed-By`. It runs a strict refresh with each signature. After a successful refresh with the successor, it drops the old fingerprint, verifies the refusal, removes the old key and verifies the refusal again. On every success it compares the cached InRelease with the bytes it asked APT to fetch.

The trial carries the expected fingerprints over a test mount. A public change needs independent authentication of both fingerprints. This exercise assumes both keys are still under the signer's control.

A failed [strict refresh](https://manpages.debian.org/trixie/apt/apt-get.8.en.html) stops the installation. APT can retain a previous index in its cache. Resolve the reported cause before trying again. For expired metadata, check the client clock and obtain a fresh signed snapshot of the verified packages. Leave the clock and expiry checks intact during the trial. Retry `apt-get update --error-on=any` and check the candidate versions before installing.

## Prepare an index from a published package pair

Use a trusted checkout with the matching package version. Verify the [release and its attestations](delivery.md) first. Run this step on a Debian or Ubuntu machine with Bash, GnuPG, apt-utils and dpkg. The input directory holds the two GitHub downloads, `SHA256SUMS` and `SHA256SUMS.sig`. Choose a new output directory for each suite on every run.

```sh
ci/prepare-apt "$DOWNLOADS" "$OUTPUT" trixie
```

Use `noble` for Ubuntu 24.04 or `resolute` for Ubuntu 26.04. The command checks the signed checksum list against the pinned release key and reconstructs native filenames. For example, APT requests a tilde in the version where GitHub uses a hyphen. The command checks both packages against the recipe, then prepares the following files.

- `dists/SUITE/Release` covers the package indexes under `main/binary-amd64/`. Review its dates, suite and hashes before signing. The index expires in seven days.
- `routes.tsv` maps each pool path to an immutable GitHub asset URL and its SHA-256 digest. Verify these against the approved release. Preserve earlier mappings when adding a new revision.
- `vtium-SUITE.sources` carries the suite and the armored public key in [Signed-By](https://manpages.debian.org/trixie/apt/apt-secure.8.en.html). This limits trust to that source. The address is reserved for the public service. Leave the file off users’ systems until the service is available.

To list vtium-config and vtium-tools in the same index, add each package and the folder with its own release downloads:

```sh
ci/prepare-apt "$DOWNLOADS" "$OUTPUT" trixie vtium-config "$CONFIG_DOWNLOADS" vtium-tools "$TOOLS_DOWNLOADS"
```

The command takes the version of each of the three from its changelog in this checkout, `debian/changelog`, `vtium-config/debian/changelog` or `vtium-tools/debian/changelog`, so check out a commit whose changelogs name the releases you downloaded. It checks each release's signed list and stops when a file of that version is missing. Keep all three in every index after alpha 19, because `vtium` recommends the other two.

No private key is needed to prepare these files. On the trusted signing machine, check the approved inventory before signing each Release as InRelease. Verify the signature and compare the signed text with the approved Release. Keep the signing key off the web server and CI runners. Repeat preparation and signing before expiry even if the packages have stayed the same.

Stage only the signed metadata, source files and exact redirects. Test key rejection, installation, upgrade and removal on a clean client before offering the source. A failed renewal must leave the previous files intact. Stop on an expired index and retain the one-time downloads.

## Stage a snapshot for a separate client

Use an isolated Debian 13 signer with `apt-utils`, `gpg`, and `gpg-agent`. Start from the reviewed packaging revision. Set `GNUPGHOME` to a dedicated test key directory and `FINGERPRINT` to the full 40-digit primary fingerprint of the test signing key. Keep the signing key separate from the build and client.

Provide the two files that passed testing in `DEBS`. The approved `SHA256SUMS` must contain exactly their two `sha256sum` lines, with bare filenames. Check those digests against the test record before signing. Computing a fresh list from unverified files would defeat the check.

```sh
ci/stage-apt "$DEBS" "$APPROVED_SUMS" "$FINGERPRINT" "$NEW_DIRECTORY"
```

The destination must be new. The script checks the package names, versions, architectures, and digests against the recipe and the approved list. It builds `pool/` and `dists/trixie/` and exports the public key in `vtium.gpg`. It signs `InRelease`, which contains the checksums of the package indexes. Each index in turn lists the package digests. This is the [APT archive signature model](https://manpages.debian.org/trixie/apt/apt-secure.8.en.html). Neither binary changes.

The test metadata expires in seven days. The snapshot is local. A public channel needs a verified way to distribute the fingerprint, key rotation, metadata renewal, and a publisher that preserves files named by earlier indexes. Approval and publication remain separate from this check.

## Try the repository on a disposable Debian 13 system

Copy the snapshot to `/srv/vtium-apt`. The `_apt` user needs read access to the files and search access to each directory. Get the signer's full expected fingerprint independently. Never trust a fingerprint simply because it came with the download.

Use a fresh amd64 guest with the standard Debian sources still enabled. Read [what the package does to your VTs](README.md#what-the-package-does-to-your-vts) before installation. Run these commands as root in the guest after setting `FINGERPRINT` to the expected value.

```bash
set -eu
[[ $FINGERPRINT =~ ^[A-F0-9]{40}$ ]] || exit 1
install -D -m 0644 /srv/vtium-apt/vtium.gpg /etc/apt/keyrings/vtium.gpg
cat > /etc/apt/sources.list.d/vtium.sources <<SOURCES
Types: deb
URIs: file:/srv/vtium-apt
Suites: trixie
Components: main
Architectures: amd64
Signed-By: /etc/apt/keyrings/vtium.gpg $FINGERPRINT
SOURCES
apt-get update --error-on=any
apt-cache policy vtium vtium-terminfo
```

Check that both candidates have the expected version and origin. The [Signed-By field](https://manpages.debian.org/trixie/apt/sources.list.5.en.html) limits which key APT accepts for this source. A signature or expiry error stops the test. Check the clock, fingerprint, and snapshot with the signer before retrying.

```sh
apt-get install vtium
vtium --version
vtium check-config
```

For a terminfo-only client, install `vtium-terminfo` alone. For an upgrade, supply the next signed snapshot, refresh the indexes, and check both candidate versions again. Run `apt-get install --only-upgrade vtium vtium-terminfo` on the console system. Reboot after saving your work to start the new version.

To remove the test setup, run these commands as root in the guest. Purging removes package configuration.

```sh
apt-get purge vtium vtium-terminfo
rm /etc/apt/sources.list.d/vtium.sources /etc/apt/keyrings/vtium.gpg
apt-get update --error-on=any
```
