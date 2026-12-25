# Review and stage a binary release

The [candidate workflow](.github/workflows/candidate.yml) runs on a manual request from `main`. The maintainer checks its packages in local virtual machines. A second [workflow](.github/workflows/draft.yml) can create a draft after the review. Neither workflow publishes a release.

The draft workflow checks signatures with the [public release key](ci/release.gpg). Verify its full fingerprint `4111C82BF418862DA67D0FDCF2011DB95923FD48` against the **Debian and Ubuntu** entry in the [official package signing fingerprints](https://packages.vtium.org/#signing-keys). Run `gpg --show-keys --fingerprint ci/release.gpg` and stop if any digit differs. Keep this link in the release notes. Never use the disposable keys from the repository tests for a download. Enable immutable releases and protect the packaging tags before the first draft. Keep release credentials out of test jobs.

## Choose a suite

Select the same suite in both workflows and the review shell. For Debian 13 use `export VTIUM_SUITE=trixie`. For Ubuntu 24.04 use `export VTIUM_SUITE=noble`, and for Ubuntu 26.04 use `export VTIUM_SUITE=resolute`. The default is trixie. The [Ubuntu trial](ubuntu.md) describes the kernel requirements and guest images.

Each suite has its own packaging tag, image pin, and version. Use the previous build for that suite, including the Ubuntu revision suffix when present. Tildes in Debian and Ubuntu file names become hyphens on GitHub. The manifest keeps both names.

## Choose a source package

vtium, vtium-config and vtium-tools are released on their own. Select `package` in both workflows, and set the same name in the review shell with `export VTIUM_PACKAGE=vtium-config`. The default is vtium. The packaging tags of the other two hold the package's name, as in `debian-trixie-amd64-vtium-config-v0.1.0-alpha.19-1`.

The workflow checks each program's signed tag, its attestations and its `SHA256SUMS` in the program's own repository. The review of vtium-config or vtium-tools runs `ci/test-suite` in containers and boots no guests, because neither package has a service. It takes the folder with the debs of the other two source packages for the same suite:

```sh
ci/delivery review "$RUN" "$OTHER_DEBS" "$OUTPUT"
```

Read `$OUTPUT/suite/log` before accepting the receipt. The steps after the review are the same for all three.

## Build and test

1. Review the recipe and CI changes on `main`. Start `candidate.yml` there. Check the build log for the upstream signed tag and release verification. The builder checks the package pair in containers. A separate job attests the two archives, `SHA256SUMS`, and `build.json`. The candidate is a temporary Actions artifact. Discard it if a step fails. Rerun the whole workflow for a new attempt.
2. Check out that exact packaging commit in a clean clone. Use the prerequisites from [the native guest instructions](README.md#boot-the-native-packages-and-prepare-a-download). Add an authenticated GitHub CLI with `gh attestation verify`, jq, OpenSSH, and GnuPG. Choose a fresh review directory outside the clone. Supply the previous trusted build and its native version.
3. Run the following command in the packaging repository. `RUN` is the successful candidate workflow run ID from its URL. `VTIUM` points to a local vtium clone with the pinned guest driver. `IMAGE` is the pinned base image.

```sh
ci/delivery review "$RUN" "$VTIUM" "$IMAGE" "$OLD_VERSION" "$OLD_BUILD" "$OUTPUT"
```

The command checks the workflow, successful attempt, commit, and provenance. Each item in `build.json` under `packages` links the native filename to the asset name and digest. The Debian filename uses `~` for the prerelease. The GitHub asset replaces it with `-`. The package bytes stay the same. The review command runs `ci/test-native` on exactly those bytes, then checks the new pass marker, image pins, versions, and manifests. The seven serial logs stay in `$OUTPUT/guest`. Review the login, live upgrade, and getty evidence before accepting `$OUTPUT/review/delivery.json`. The receipt records the hashes of the private evidence. GitHub relies on the maintainer's signed approval of that review and cannot replay the private boots.

## Approve the tested files

The release signer supplies detached binary OpenPGP signatures for `SHA256SUMS` in `$OUTPUT/review`. Each signature adds `.sig` to its file's name. Inspect the candidate checksums and the reviewed key fingerprints on the signing machine. Keep the secret key there. After the maintainer authorizes the release, run the following commands in order. Stop at the first failure.

```sh
ci/delivery approve "$OUTPUT/review" >"$OUTPUT/approval.json" &&
    tag=$(ci/delivery tag) &&
    git tag -s "$tag" -F "$OUTPUT/approval.json" HEAD &&
    git push origin "refs/tags/$tag"
```

The tag identifies one target, architecture, upstream release, and native revision. Its SSH signature binds the approval to the recipe commit. The message includes the public detached signatures. When the candidate changes, increase the packaging revision and repeat the review.

## Stage and verify

Dispatch `draft.yml` on the same commit of `main`. The workflow verifies the signed tag, the original run and attempt, the package hashes, and detached signatures. It attests the complete set and checks every file again before creating a draft. An existing release must match every asset name and digest. A missing or changed file stops the job. Investigate partial uploads by hand. No step overwrites a release.

Review the draft assets before publishing. After publication confirm GitHub marks the release immutable. Download every file from the specific tag to an empty directory and check the detached signatures against the independently confirmed key. Set `KEYRING` to the absolute path of the verified public keyring. Set `RECIPE_COMMIT` to the full commit ID from the verified packaging tag. Check the signatures and attestations before installing anything.

```sh
gpgv --keyring "$KEYRING" SHA256SUMS.sig SHA256SUMS || exit 1
sha256sum --check --strict SHA256SUMS || exit 1
for f in ./*; do
    gh attestation verify "$f" -R vtium/vtium-debian \
        --signer-workflow vtium/vtium-debian/.github/workflows/draft.yml \
        --source-ref refs/heads/main --source-digest "$RECIPE_COMMIT" \
        --deny-self-hosted-runners || exit 1
done
```

Serve package downloads from GitHub Releases. Add a website link only after a clean client installs that revision. A package repository needs separate signed indexes, key distribution, and native client tests.

Run `./test-delivery` to exercise the approval checks without network access. It creates temporary keys and substitutes a local GitHub client and guest fixture. It never signs a production tag.
