# Test VTium packages on Ubuntu

These are local trials. Before checking a release, compare the [public key](ci/release.gpg) with the **Debian and Ubuntu** entry in the [official package signing fingerprints](https://packages.vtium.org/#signing-keys). Follow [binary release verification](delivery.md). Use a separate output directory for every suite and revision.

| Suite | Revision suffix | Compiler packages | Pinned amd64 VM image |
|---|---|---|---|
| Ubuntu 24.04 LTS (`noble`) | `~ubuntu24.04` | `rustc-1.91` and `cargo-1.91` | [Noble, 15 December 2026](https://cloud-images.ubuntu.com/noble/20261215/noble-server-cloudimg-amd64.img) |
| Ubuntu 26.04 LTS (`resolute`) | `~ubuntu26.04` | `rustc` and `cargo` | [Resolute, 12 December 2026](https://cloud-images.ubuntu.com/resolute/20261212/resolute-server-cloudimg-amd64.img) |

The Ubuntu build adds its suffix to the revision in the staged changelog. For example, `0.1.0~alpha.17-1~ubuntu24.04` sorts before `0.1.0~alpha.17-1~ubuntu26.04`. The packages for the two suites have different filenames, including `vtium-terminfo`. The Debian build keeps its existing revision and remains the default when you omit the suite.

## Build and check one suite

Run these commands as a regular user with Docker. The source pins and offline build follow the [Debian recipe](README.md). The Ubuntu base images are pinned in [ci/suite](ci/suite). Ubuntu's build dependencies come from its mirrors and can change. Retain the image ID, build log, and `.buildinfo` with the result.

```sh
suite=noble
out=$(mktemp -d)
ci/build-deb "$out/build" "$suite" &&
    ci/test-apt "$out/build" "$suite"
```

Repeat with `suite=resolute`. Each suite uses its own compiler, runtime container, and APT client. [The signed APT trial](apt.md) checks the same files that passed lintian and installation. The signing keys last only for the trial. To stage a local signed snapshot separately, append the suite to the four arguments of `ci/stage-apt`. In the test client's source entry, replace `trixie` with that suite. Keep the suites in separate directories.

## Boot the packages

Use the [guest prerequisites](README.md#boot-the-native-packages-and-prepare-a-download) and GNU patch. Set `VTIUM` to a local vtium clone that contains the pinned driver commit. Set `IMAGE` to the corresponding cloud image above. Follow [Canonical's checksum instructions](https://ubuntu.com/docs/public-images/public-images-how-to/verify-image-checksum/) to verify the signed manifest. The driver also checks the image against the suite's committed SHA-256 digest.

Set `OLD_BUILD` to a previous build directory for the same suite. This example uses Alpha 13 packages. Use the full version from the previous package filenames for other revisions.

```sh
case "$suite" in
    noble) previous='0.1.0~alpha.13-1~ubuntu24.04' ;;
    resolute) previous='0.1.0~alpha.13-1~ubuntu26.04' ;;
    *) exit 1 ;;
esac
ci/test-ubuntu "$VTIUM" &&
    ci/test-native "$VTIUM" "$IMAGE" "$previous" "$OLD_BUILD" \
        "$out/build" "$out/guests" "$suite" &&
    ci/prepare-download "$out/build" "$out/guests" "$out/download" "$suite"
```

The adapter [patches a temporary export](ci/native/ubuntu.patch) of the shared driver to recognize Ubuntu and its revision suffixes. The test runner checks this adapter against sample logs first. The original vtium checkout stays unchanged.

The provisioning boot installs runtime dependencies, `needrestart`, and the generic kernel. Noble uses the hardware enablement (HWE) kernel because the original kernel predates the console's Linux 6.12 requirement. Each offline boot checks the suite and kernel and records the installed `needrestart` version. The test guests mask snapd to avoid waiting on the Snap Store during offline shutdown. Package upgrades keep direct and seat sessions running through a [needrestart rule](debian/needrestart.conf).

Keep the result directories private. A successful trial prepares the console and terminfo downloads for review. Publication is a separate step.
