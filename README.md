# VTium for Debian and Ubuntu

For direct downloads, run `gpg --show-keys --fingerprint ci/release.gpg` and compare the full fingerprint with the **Debian and Ubuntu** entry in the [official package signing fingerprints](https://packages.vtium.org/#signing-keys). Stop if they differ. Verify the signature on `SHA256SUMS`, then check both packages against that file. See the [release checks](delivery.md).

This repository is the Debian packaging of [vtium](https://github.com/vtium/vtium), a terminal for the Linux console that draws through KMS/DRM. It builds `.deb` files for Debian 13 (trixie) and later from each vtium release, the same way [vtium-arch](https://github.com/vtium/vtium-arch) builds vtium's Arch Linux packages. Debian 13 is the first release whose kernel, Linux 6.12, meets vtium's kernel floor. The [release procedure](delivery.md) checks all packages before staging a draft. [Testing a signed APT repository](apt.md) explains how to check the packages before publication.

[The Ubuntu trials](ubuntu.md) build separate packages for Ubuntu 24.04 and 26.04. They use the same sources as Debian with a native compiler and APT index for each suite.

## The packages

| Package | What it installs | What it builds from |
|---|---|---|
| `vtium` | the console for a desktop or laptop, with the features `images logind gpu bidi libseat filters scroll-pan split session-processes`, the GPU path on by default, the image and font helpers, vtium's font files and the font sets in `/etc/vtium/fonts`, the same build as vtium-arch's `vtium` | a release: the tag `v0.1.0-alpha.18`, from its source archive and its vendor archive |
| `vtium-terminfo` | vtium's terminfo entry `xterm-vtium` and its alias `vtium`, which `vtium` depends on, and which a machine that reaches a vtium console over ssh installs alone | the same release as `vtium` |
| `vtium-config` | [vtium's configuration tool](https://github.com/vtium/vtium-config), which runs as `vtium config`, `vtium-config` or `vtcfg` | a release of vtium-config: the tag `v0.1.0-alpha.19` |
| `vtium-tools-vt` | the command `vt`, a short name for `vtium-tools` | the same release as `vtium-tools` |
| `vtium-tools` | [small tools for the terminal](https://github.com/vtium/vtium-tools): a markdown reader, an ANSI art viewer and a command that copies text, also as `vtium-clipboard` and `vticlip` | a release of vtium-tools: the tag `v0.1.0-alpha.19` |

The console, vtium-config and vtium-tools are released at different times, so each has a source package of its own. The console's is at the top of this repository. The other two are in [vtium-config](vtium-config) and [vtium-tools](vtium-tools), each with its own `debian/` and `sources.tsv`.

Up to 0.1.0~alpha.18, `vtium` held `vtium-config` and `vtium-clipboard`. It now recommends the packages `vtium-config` and `vtium-tools`, so a default installation still brings them. `apt install --no-install-recommends vtium` gives you the console alone, which runs from a `vtium.conf` that you write by hand.

The command `vt` comes only when you ask for it, with `apt install vtium-tools-vt`. Debian and Ubuntu have another package with a `/usr/bin/vt`, [vt](https://packages.debian.org/trixie/vt), and only one of the two can be installed. To move the command into `vtium-tools`, change the line `VT_PACKAGE` in `vtium-tools/debian/rules`.

The packages are built for amd64. vtium-arch's other recipes, the smallest console (minspec), the builds from vtium's `main` and `vtium-fonts`, have no Debian package yet.

## Installing

When a [release](https://github.com/vtium/vtium-debian/releases) offers both packages, download the matching `.deb` files, `SHA256SUMS`, and `SHA256SUMS.sig` to an empty directory. Verify the [release signatures and attestations](delivery.md#stage-and-verify) before installing them. APT also installs their dependencies.

From alpha 19 on, `vtium-config` and `vtium-tools` are packages of their own, with releases of their own on the same page. apt cannot find them by itself while no repository offers them. Download and verify their files the same way, and name them in the same `apt install` command. If you upgrade from alpha 18 with only the two files that the command below names, the commands `vtium-config`, `vtcfg`, `vtium-clipboard` and `vticlip` are gone until you install the new packages. Your files in `/etc/vtium` stay. The upgrade ends with a message that names each package you still need.

```sh
sha256sum --check --strict SHA256SUMS &&
    sudo apt install ./vtium-terminfo_*_all.deb ./vtium_*_amd64.deb
```

The checksum list detects a damaged download. Anyone who can replace both downloads and the list can change the checksums too. The signed APT channel is still under test. See the [client setup for a test repository](apt.md#try-the-repository-on-a-disposable-debian-13-system).

`vtium` recommends Mesa's EGL and GBM libraries, which the GPU path opens when it starts, and `libpam-systemd`, which seat mode's session needs. Without the Mesa libraries vtium draws on the CPU.

With Linux 6.12 or later, Landlock ABI 6 and the accounts `vtium` and `vtium-session`, vtium runs each console in its own process. Otherwise it runs as one root process and logs the reason.

## What the package does to your VTs

The package does to your VTs what vtium-arch's console packages do, and [vtium-arch's README](https://github.com/vtium/vtium-arch#what-a-console-package-does-to-your-vts) and vtium's [install guide](https://github.com/vtium/vtium/blob/main/docs/install.md#what-the-install-does-to-your-vts) describe it. In short:

- A first install creates the accounts `vtium`, `vtium-session` and `vtium-image` with `systemd-sysusers`, then runs `vtium console enable --direct --all`, which gives vtium every VT that no display manager, greeter, graphical session or kmscon holds. systemd starts vtium on those VTs from the next boot; the install starts nothing now.
- `vtium console` refuses on a machine not booted with systemd, such as a chroot or a container, and while kmscon holds the template link `autovt@.service`. The install then succeeds all the same, and its message gives the reason and the command to run once the reason is gone, `sudo vtium console enable --direct --all`.
- An upgrade changes no VT and restarts no vtium, because a restart ends every session on its VT. Its message names each vtium that still runs the old build, including `vtium-seat-split@ttyN.service` in seat mode with the privilege split.
- An upgrade runs `vtium activate-shipped`, which activates the resources the new version ships and the one before did not, such as a new shader. It changes `/etc/vtium/batch.conf` only when that file exists, keeps the earlier file as `/etc/vtium/batch.conf.bak`, and leaves a resource you deactivated inactive.
- `apt remove vtium` first runs `vtium console disable --all`, which gives back the template link and the gettys the claim took, and stops nothing. The message at its end names each link to vtium's units that is left, with the commands that remove it. Installing vtium again after a removal claims the free VTs as a first install does.

To use seat mode, run `sudo vtium console enable --seat --all`. With no mode, `vtium console enable` changes nothing and says which mode fits your machine. The package ships vtium's own PAM file for seat mode, `/etc/pam.d/vtium`. It uses `pam_systemd` for logind or `pam_elogind` for elogind.

## How the packages build

`debian/rules` calls vtium's own make targets, as vtium-arch's recipes do, so which file goes where lives in vtium's tree: `make font-files`, `make cullet-mono` and `make install-build` build, and `make install` and `make install-terminfo` stage the two packages. The build settings are vtium-arch's: `PREFIX=/usr`, the features above, `HWACCEL=on`, `DISPLAY_BUFFERS=3`, and the default font sets. The comments in `debian/rules` give each one.

vtium-config and vtium-tools build with `make build` and `make install` of their own trees. Each of the three builds also writes `crate-notices.txt`, the copyright notices of the crates that its programs link, with a Python script. vtium's source holds the script, and the other two have it in their vendor archives. The packages install the file in `/usr/share/licenses/PACKAGE/`. vtium-config is built with the same defaults for `HWACCEL` and `DISPLAY_BUFFERS` as the console, so it shows the ones that the installed console has.

The build needs no network. `prepare-source` lays out the tree first, from the files `sources.tsv` pins by SHA-256: the release's source archive, its vendor archive, which holds the source of every crate vtium builds with, its crate manifest, the font sources vtium pins, and FontForge 20251009's source. Debian 13 carries FontForge 20230101, which builds Cullet Mono's faces with other bytes than vtium pins, so the build compiles FontForge 20251009 and runs it only to build the faces; the packages do not ship it. vtium needs Rust 1.88 or later and Debian 13 carries 1.85, so the build takes `rustc` and `cargo` from trixie-backports. The packages themselves need no backport.

`ci/build-deb` runs the whole build in Debian 13 containers with docker, which must run without sudo:

```sh
ci/build-deb /tmp/vtium-debian-out
```

It lays out the tree, builds an image with the build dependencies, builds the packages in it with the container's network turned off, runs lintian, and installs the packages in a fresh `debian:trixie` container. There `ci/check-runtime` checks the version, features, helpers, seat unit, PAM file, configuration, terminfo and service accounts with no compiler installed. The build then removes and purges the packages and checks what remains. The packages land in `OUT/debs`. The build records their digests in `OUT/SHA256SUMS` before the first installation. CI then runs `ci/test-apt OUT` before uploading the binaries.

To build another source package, name the suite and the package after the output folder. vtium-config depends on the console, so its installation test also needs the console's packages:

```sh
ci/build-deb /tmp/vtium-config-out trixie vtium-config /tmp/vtium-debian-out/debs
ci/build-deb /tmp/vtium-tools-out trixie vtium-tools
```

`ci/test-suite DEBS` takes a folder with the packages of all three. In fresh containers it installs the console alone and everything together. It upgrades the published alpha 18 packages with each of apt's commands and with unattended-upgrades, and checks that your `vtium.conf` and `batch.conf` survive. It also installs beside another package that owns `/usr/bin/vt`, and removes everything again.

To build on a Debian 13 machine of your own instead, enable trixie-backports, then:

```sh
./prepare-source /tmp/vtium-build
cd /tmp/vtium-build/vtium-*
sudo apt install -t trixie-backports rustc cargo
sudo apt build-dep ./
dpkg-buildpackage -b -uc -us
```

### Try files before a release

`--files DIR` builds a trial from files that are not a release's. Make them in a checkout of the program, at the commit you want to try. The version must hold a plus sign, and must sort between the last release and the next one:

```sh
make release-files RELEASE_DIR=/tmp/files VERSION=0.1.0-alpha.18+$(git rev-parse --short=12 HEAD)
```

In a checkout of vtium the command is `make vendor-archive`, with `VENDOR_DIR` and `VENDOR_VERSION`. Then build the packages here:

```sh
ci/build-deb --files /tmp/files /tmp/vtium-config-out trixie vtium-config /tmp/vtium-debian-out/debs
```

The trial's files are checked against their own `SHA256SUMS`. The delivery scripts refuse a version with a plus sign, so a trial cannot be released.

`debian/copyright` is in DEP-5 form, from vtium's `COPYING` and the licenses of the crates in the vendor archive. The build checks it against the release's crate manifest and stops on a crate license it does not cover (`debian/check-copyright`, which all three source packages use). The packages keep the license files vtium's `make install` stages in `/usr/share/licenses/vtium/` and `/usr/share/licenses/vtium-terminfo/`, where vtium's `COPYING` names the texts beside it; lintian reports those as information only. `debian/*.lintian-overrides` say why each override stands.

## How a new release reaches the packages

The watcher, `.github/workflows/update.yml`, looks for a new release of vtium, vtium-config and vtium-tools every day, when it is run by hand, and at once when this repository gets a `repository_dispatch` event of type `vtium-release`, `vtium-config-release` or `vtium-tools-release`. Each program gets a pull request of its own. When vtium has published a release newer than the one the packaging builds, pre-releases included, `./bump-release` moves `sources.tsv` to that release's files, with the SHA-256 values from the release's `SHA256SUMS`, adds an entry for the new version to `debian/changelog`, and rewrites the tag in the table above. The watcher checks the build provenance attestation of each new file, then opens a pull request from the branch `bump/vtium-release`, `bump/vtium-config-release` or `bump/vtium-tools-release` and queues it to merge. GitHub makes and signs the commit for `ci/open-bump`, so it shows as verified, with the owner of `BUMP_PAT` as its author.

The build, `.github/workflows/build.yml`, runs `ci/build-deb` and the tests for each pull request, each push to main and by hand. Its check `gate`, which main's branch rule can require, lets the pull request merge. The separate [candidate and draft workflows](delivery.md) use a signed approval after the tests in two booted guests.

`./bump-release vtium-config` and `./bump-release vtium-tools` move the other two source packages in the same way, from the releases of their own repositories. The watcher runs all three commands. While a program has no release yet, its run says so in a notice and changes nothing. Its `sources.tsv` has no rows then, and the first bump writes them.

The watcher needs the secret `BUMP_PAT`: a fine-grained token whose resource owner is the vtium organization, with Contents and Pull requests set to read and write on this repository. A pull request opened with the workflow's own `GITHUB_TOKEN` starts no workflow, so nothing would build it, and the watcher stops when `BUMP_PAT` is unset. To hold a bump for review, add an empty file `ci/.no-auto-merge`: the watcher still opens the pull request, which then waits for the maintainer. On main the file holds the pull requests of all three programs, and on one pull request's branch it holds that one.

## Testing

```sh
./test-bump-release
./test-open-bump
./test-seat-split
./test-prepare-source
./test-build-candidate
```

`test-seat-split` gives the maintainer scripts a stand-in for systemd and checks the upgrade and removal messages for a running seat with the privilege split. It leaves your VTs alone. It also checks what an upgrade says about newly shipped resources and about the commands that left the package, and needs dpkg.

`test-bump-release` tests `bump-release` in a scratch clone with stand-in answers from GitHub, and needs git, jq and dpkg. `test-open-bump` tests `ci/open-bump` in scratch repositories with a stand-in for `gh`, and needs git and jq.

`test-prepare-source` lays out build trees from small stand-ins for the releases, and needs tar and zstd.

`test-build-candidate` runs `ci/build-candidate` against a local release with a signed tag, and stand-ins for curl and gh. It checks what the script asks for each file, and that a wrong tag, file or attestation stops it before the build. It needs git, jq and ssh-keygen.

## Boot the native packages and prepare a download

Use the two build directories from `ci/build-deb`. Keep the older pair and its original checksums. This example upgrades Alpha 13 to the candidate revision in `debian/changelog`. Set `VTIUM` to a clone of vtium/vtium containing the [pinned driver](https://github.com/vtium/vtium/tree/2d77f3ac13151ff1d0f1ae3fce39e7bc1000d3f4/tools/tier3/native). The packager pins that tool independently of the source release and its vendored dependencies.

Use Linux x86_64 with KVM, rustc, Python 3.11 or newer, QEMU, and xorriso. Set `IMAGE` to `debian-13-generic-amd64-20261015-2632.qcow2`, the pristine cloud image pinned by `ci/native/image.sha256`. Only the seed boot uses networking to install runtime dependencies from Debian. These dependencies can change with the mirror. Both test guests then run offline with systemd and logind.

```sh
out=$(mktemp -d)
ci/test-native "$VTIUM" "$IMAGE" 0.1.0~alpha.13-1 "$OLD_BUILD" "$NEW_BUILD" "$out/guests" &&
    ci/prepare-download "$NEW_BUILD" "$out/guests" "$out/download"
```

The two guests check installation, an upgrade under a live shell, a saved look and font, UK keyboard, removal, and login after reboot. Keep the logs and captures for review. Keep the disks private. A failed boot stops preparation. Use a fresh directory for a new run.

The second command needs trusted build and test directories. It checks the run ID and candidate version and compares the copied packages against the build and guest manifests. The output holds the two tested files, a checksum list, and manual installation instructions for this revision. The command does not publish anything. Verify the download separately before listing it in release notes. [The APT trial](apt.md) checks signed updates separately.

Run `./test-prepare-download` to check a missing pass, a stale run ID, a changed package, and a mismatched manifest without booting a guest.

### Protect a graphical login

After `ci/test-native` passes, keep its trusted result directory and the original cloud image in place. The optional LightDM test starts from a fresh overlay of the seed disk. It uses a cache of Debian 13 amd64 packages for the graphical desktop. Use an empty directory for that cache. Only the Docker command below needs networking.

```sh
mkdir "$out/cache"
docker run --rm -v "$out/cache:/out" debian:trixie sh -ec '
    apt-get update
    apt-get install --download-only --no-install-recommends -y \
        lightdm lightdm-gtk-greeter xserver-xorg-core xserver-xorg-input-libinput \
        x11-xserver-utils xauth dbus-x11 fonts-dejavu-core xkb-data
    cp /var/cache/apt/archives/*.deb /out'
ci/test-lightdm "$VTIUM" "$out/guests" "$out/cache" "$out/desktop"
```

The cache must match the Debian packages available when the seed boot ran. The guest uses apt offline. A missing dependency stops the test. The driver records the dependency hashes in `desktop/dependencies`. The active LightDM login must keep VT 1 through installation and removal. After reboot the login must own VT 1 and vtium must be active on VT 3. The test checks the display manager process and login session within each boot. A successful run writes the original guest run ID in `desktop/passed`.

## License

The files in this repository are under the MIT license, as vtium is.
