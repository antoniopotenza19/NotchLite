# NotchLite Companion: Android and iPhone

The native apps in `companion/` are clients of the local protocol described in [PHONE-SHARE.md](PHONE-SHARE.md). They have a dark Graphite interface, a local scanner and a field for pasting the QR. They use no accounts, cloud, telemetry or Bluetooth. This preview keeps pairing and tokens in memory only.

## How to try them

1. PC and phone must be on the same LAN, with a private IPv4 address. Start the local session on NotchLite's Phone page.
2. Open the companion and scan the PC's QR, or paste its text.
3. Press **Associa al PC** (Pair with the PC). Compare the code shown on the two devices and approve on the PC only if it matches. Approval expires after 120 seconds.
4. To send, use **Invia un file al PC** (Send a file to the PC), choose a file and approve the offer on the PC. To receive, choose **Ricevi e salva** (Receive and save) and a local destination. A file can be at most 256 MiB. One transfer per direction is allowed. **Annulla trasferimento** (Cancel transfer) stops the current operation.
5. Keep the companion open during operations. If you switch to another app, polling and network operations stop; there is no background service. Coming back to the foreground may query the session still in memory, without pairing again automatically.

Confirmation to the PC is sent after the Android destination closes successfully, or after the iOS export completes. If the file is saved but the network confirmation fails, use **Conferma file già salvato** (Confirm file already saved); you do not have to download it a second time. A cancelled reception does not send the confirmation. Android tries to remove the partial document it has just created, but a document provider that refuses deletion may require removing it by hand.

## Android: installable APK

Minimum requirement Android 8 (API 26). In the **Native companions** workflow, the Android job runs the parser tests and produces the artifact `NotchLite-Companion-Android-debug`, which contains the preview APK. The debug APK is signed with the runner's debug key, not a distribution key: builds from different runners may require uninstalling the previous preview before installing the next.

Download the APK from a successful build of the repository, move it to the phone and open it; Android asks you to allow installation from the chosen source. The camera is used only by the scanner and is optional: manual entry works without the camera permission. No generic file access permissions are needed: selecting and saving use the Storage Access Framework.

To build from source: JDK 17, Gradle 8.9 and Android SDK 35. The project pins AGP 8.7.3 and Kotlin 2.0.21. From the `companion/android` folder:

```sh
gradle :app:testDebugUnitTest :app:assembleDebug --no-daemon
```

The runtime dependencies are AndroidX, Kotlin/coroutines, ZXing Android Embedded and ZXing core; there is no cloud scanner. The **Licenze open source** (Open source licenses) button shows `companion/NOTICE`, the full Apache license and the notices found in the JAR/AAR archives resolved by the build. The iOS source adds no dependencies beyond the Apple frameworks.

## iPhone: Xcode source, simulator artifact

Minimum requirement iOS 17. Open `companion/ios/NotchLiteCompanion.xcodeproj` on a Mac with Xcode, select the target `NotchLiteCompanion` and set up your signing team to run it on an iPhone. Physical installation depends on your account's Apple signing and provisioning. This preview contains no signing profile and no TestFlight/App Store distribution.

The macOS CI job compiles without signing for the **iOS Simulator** and publishes `NotchLite-Companion-iOS-simulator-unsigned`, with the `.app` bundle in a tar.gz archive that keeps permissions and links. This `.app` is not an IPA installable on an iPhone. A simulator build does not check the camera or transfers over the LAN of a physical device.

```sh
swift test --package-path companion/ios
xcodebuild -project companion/ios/NotchLiteCompanion.xcodeproj \
  -scheme NotchLiteCompanion -sdk iphonesimulator \
  -destination 'generic/platform=iOS Simulator' CODE_SIGNING_ALLOWED=NO build
```

## Implemented boundaries and checks

The parser accepts only `notchlite://pair` version 1 with unique, complete parameters, a literal RFC1918 IPv4, a valid port, and a hexadecimal pin and secret of 64 characters. It refuses DNS, public addresses, loopback, multicast, URLs with userinfo/path/fragment, duplicate parameters and input over 2 KiB. The test fixtures contain only repeated synthetic values.

Connections use only HTTPS on the QR's host and port. The SHA-256 pin of the leaf DER certificate is verified in the TLS callback before the secret is sent. Checks of the certificate's validity and IP identity are kept; the PC's certificate must include the LAN address in the SANs. Android uses an SSLContext per instance without changing the global trust manager or hostname verifier. iOS anchors the single TLS evaluation to the pinned leaf, invokes the platform's TLS evaluation with an SSL policy for that host, and disables network fetches for evaluating the certificate. The apps refuse HTTP redirects. Wrong pin, dates and IP identity must also be checked against real runtimes, besides the source review.

JSON replies are limited to 64 KiB. Upload and download are streamed to disk, with a known size and a 256 MiB limit; a download whose Content-Length differs from the offer fails. iOS prepares a temporary copy of the selected file in blocks, to give URLSession an immutable source with an exact length; it is deleted after the operation. No complete file is loaded into an application buffer. The token is not saved in preferences, Keychain or backup. No automatic pairing deep link is published: connecting requires an explicit action in the app.

The pure Android and Swift tests check the parser, including disallowed endpoints, duplicates and malformed credentials. The workflow compiles both clients. The actual results of the CI runs are the evidence of compilation: this document does not declare jobs still running as passed. The real camera, iOS LAN permissions, TLS and transfers between devices, file providers, interruptions and consumption need later tests on phones. No GUI tests or installations on devices were done in this iteration, as the user requested.

## Technical sources

- [AGP / Gradle compatibility](https://developer.android.com/build/releases/about-agp).
- [ZXing Android Embedded 4.3.0](https://github.com/journeyapps/zxing-android-embedded/releases/tag/v4.3.0).
- [ZXing core and notices](https://github.com/zxing/zxing/tree/zxing-3.5.3).
- [Gradle GitHub Actions](https://docs.gradle.org/current/userguide/github-actions.html).
- [Apple: TLS anchor certificates](https://developer.apple.com/documentation/security/sectrustsetanchorcertificates(_:_:)).
- [Apple: connection security](https://developer.apple.com/documentation/security/preventing-insecure-network-connections).
