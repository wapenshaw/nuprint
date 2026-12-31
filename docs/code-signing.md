# Code signing policy

This page says which NuPrint downloads are signed, by what, and how to check one before you install it.

## What is signed today

| Download | Signature | How to check it |
| --- | --- | --- |
| All installers, from the next release on | GitHub build provenance attestation | [Check a download](#check-a-download) |
| Windows `NuPrint_<version>_x64-setup.exe` | Not code-signed up to 1.6.0. Later releases are signed with the project's [Certum certificate](#windows-certificate) | SmartScreen warns on first launch |
| Windows, from the Microsoft Store (not yet published) | Signed by Microsoft when the Store publishes it | Windows checks it on install; see [Microsoft Store](microsoft-store.md) |
| macOS `.dmg` | Signed ad hoc, not notarized | Gatekeeper blocks the first launch |
| Linux `.deb`, `.rpm` and AppImage | Attestation only | [Check a download](#check-a-download) |
| Updates installed from inside the desktop app | NuPrint's updater key | The updater verifies the signed update before installing; see [updates](#updates) |

The [user guide](user-guide.md#installing) shows how to get past the Windows and macOS warnings. Notarizing the macOS app needs a paid Apple Developer account and is not planned for now; see the [backlog](backlog.md#desktop-app).

## How releases are built

Every release installer is built by the [release workflow](../.github/workflows/release.yml) on GitHub-hosted runners, from a tagged commit of this repository's `master` branch. [Test builds](building.md#test-builds), published as pre-releases named `test-<number>`, come from the same workflow and carry an attestation, but can be built from another branch and are never code-signed. Changes reach `master` only through pull requests. Nothing is built or signed on a developer's computer.

Each build job records a signed attestation for the files it produces. The attestation names the repository, the workflow, the commit and the run that built the file, and is kept by GitHub in the repository's [attestations](https://github.com/wapenshaw/nuprint/attestations) list.

The release workflow signs the Windows app, its uninstaller and then the installer that contains them, with a timestamp so the signatures outlast the certificate. Only a build of `master` can use the certificate, and it fails rather than publish a file whose signature isn't valid. Only files built from this repository's source are signed with the project's certificate. Third-party files packaged with the app, such as `pdfium.dll` from [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries), are shipped as their authors publish them and are not signed by NuPrint.

## Updates

The desktop app installs a newer release from **Settings → Updates** on Windows and macOS; on Linux, the update page opens the release. CI signs the Windows update and macOS updater archives with the project's minisign-format key pair. The private half is available only to the release workflow; the public half is built into the app. The updater installs only a signature that matches the version it offered, so an older release cannot be passed off as a newer one. The latest release publishes one `latest.json` manifest.

This proves that an update came from NuPrint's release workflow. It doesn't replace the Windows and macOS code signing above.

## Check a download

With the [GitHub CLI](https://cli.github.com) installed and signed in, run this in the folder you downloaded the installer to:

```sh
gh attestation verify NuPrint_1.2.3_x64-setup.exe --repo wapenshaw/nuprint
```

Use the installer's real file name. A good result lists the workflow and commit that built the file. If the command reports no matching attestation, the file was not built by NuPrint's release workflow: don't install it, and [report it](../SECURITY.md).

`SHA256SUMS` in each release lists the checksum of every installer. It catches a damaged download, but it is published next to the installers, so it doesn't prove where they came from; the attestation does.

## Windows certificate

The certificate is Certum's Open Source Code Signing in the Cloud, issued to the maintainer as **Open Source Developer Siddharth Abbineni** and valid from 2026-12-31 to 2027-12-31. Its SHA-1 thumbprint is `EC985AC823B89310CAAEAC5804B660D865C970D4`. Its private key never leaves Certum's SimplySign service. For each release, the Windows build installs Certum's SimplySign Desktop (a pinned version and checksum), signs in after the app is compiled, signs, and signs out before anything else runs.

SmartScreen can still warn about a signed installer until enough people have installed files signed with the same certificate. The warning then names the publisher instead of saying it is unknown.

### Setting it up

The build reads three values from the repository's `windows-signing` environment, which only `master` can use:

| Name | Kind | Value |
| --- | --- | --- |
| `CERTUM_EMAIL` | Secret | The SimplySign account's e-mail address |
| `CERTUM_OTP_URI` | Secret | The whole `otpauth://totp/...` address in the account's QR code |
| `CERTUM_CERT_SHA1` | Variable | The certificate's SHA-1 thumbprint: 40 digits, no spaces. Signing is off while it isn't set |

1. In Certum's panel choose **Activate certificate**, a key stored in the cloud, **RSA** with at least 3072 bits, and the e-mail address for the SimplySign account.
2. When the certificate is issued, Certum sends a link and, separately, a code. Open the link and enter the code to see a QR code. Scan it with the SimplySign phone app, and before closing the page also copy the `otpauth://` address the QR code contains: the phone app doesn't show it again.
3. Store the values. The first two commands ask for the secret, so it stays out of the shell history:

   ```sh
   gh secret set CERTUM_EMAIL --env windows-signing
   gh secret set CERTUM_OTP_URI --env windows-signing
   gh variable set CERTUM_CERT_SHA1 --env windows-signing --body <thumbprint>
   ```

4. Run the release workflow by hand from `master` without a tag, which builds and signs without releasing, and check the installer it uploads.

Together, the e-mail address and the `otpauth://` address can sign as NuPrint. Keep them nowhere else, delete any screenshot of the QR code, and if they leak, get a new QR code from Certum and ask Certum to revoke the certificate. A renewed certificate has a new thumbprint, so update `CERTUM_CERT_SHA1`.

## Team roles

| Role | Members |
| --- | --- |
| Committers and reviewers | [wapenshaw](https://github.com/wapenshaw) |
| Approvers | [wapenshaw](https://github.com/wapenshaw) |

Committers and reviewers can change the source; changes from anyone else are reviewed before they are merged. Approvers approve each release by merging its release pull request, which starts the build that signs it. Every member must use multi-factor authentication on GitHub and on any signing service the project uses.

## Privacy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. NuPrint talks to the Bluetooth printer you choose, and to GitHub only when you check for updates: with **Check for updates** in Settings → Updates, or each time NuPrint starts if you turn that option on (it is off until you do). A check downloads the newest release's update manifest, and the update itself if you choose to install it. Nothing about you, your printers or your documents is sent. NuPrint has no telemetry or account, and it keeps its queue, settings and logs on your computer.
