# Phone: QR and files on the local network

0.1.6 introduces a preview with native Android and iPhone companions. The feature is off at first, in existing profiles too. The switch makes the page available; the server starts only with **Start QR pairing**. Compilation and protocol tests are separate from tests with real phones, which are still needed.

The visual reference is [Noci Share](https://www.instagram.com/p/DgEXHeggzMe/). Protocol and apps are independent implementations. The user chose native apps and LAN only: no tunnel, relay or cloud. The QR is scanned in the companion, not in Safari or Chrome.

## Use

1. In Settings turn on **Phone link (LAN)**; choose **Graphite** in Appearance.
2. Open the Phone page. **Choose network** lists the PC's private IPv4 addresses: if there is more than one, choose the one on the same network as the phone. No network search starts in the page's constructor.
3. **Start QR pairing** opens the QR window. Scan it in the companion. The secret is single-use; approval must come within two minutes of starting.
4. Compare the code on phone and PC, then press **Codes match: allow** on the PC. The phone's name alone does not prove its identity.
5. Choose a file from the phone: the PC shows name and size and waits for **Accept file**. From the PC, select the Phone page and drag in a file; the companion lets you download and save it.
6. **Stop/Disconnect**, turning the feature off or exiting revokes the session. Closing the QR window cancels the waiting session at the UI's next tick.

Files received on the PC go to `%LOCALAPPDATA%\NotchLite\Received`, in one subfolder per transfer, without opening automatically or overwriting. One incoming and one outgoing file, at most 256 MiB each. Folders and multiple selections are not supported.

The devices must be on the same reachable network. Isolated guest networks, VPNs or firewalls may block the connection. No exceptions are added to the Windows firewall automatically. The Windows app and the phones are not opened during this preparation.

## Session and resources

The PC generates a temporary TLS certificate and a random 256-bit secret. The QR contains the private IPv4, the port, the DER SHA-256 fingerprint and the secret. The companion verifies the pin before sending credentials and refuses redirects, DNS and public IPs in the QR. The first send consumes the secret; it creates an ID, a separate waiting token and a comparison code. Only consent to that exact ID on the PC releases the session token.

This is a temporary session with a pin and a bearer token, not mTLS or permanent pairing. The secrets stay in memory. After a restart or Stop, a new QR is needed. The certificate lasts 24 hours: after it expires, begin a new session with Stop and Start. The two minutes concern pairing; an approved session lasts until it is revoked or the app exits. Each request closes its own HTTP connection: that does not revoke the token. Losing Wi-Fi or suddenly closing the companion is not the same as Stop on the PC.

Files are streamed, with bounded buffers, consent before upload, names validated as single Windows names, and creation without overwriting. No whole file is loaded into the PC's RAM. Stop revokes the session and closes the listener and sockets; the wait on the UI is bounded. Disk I/O blocked by the system may complete later. A rename already handed to the system may also finish after Stop; operations not yet started are cancelled. We do not promise fixed release times for every kernel resource.

It adds no remote shell, arbitrary file browsing, clipboard, SMS, contacts or control of the PC. The QR does not install the iPhone app: a device needs a signed build. A simulator build cannot be installed on an iPhone. See [companion and builds](COMPANION.md).

## Bluetooth

Not implemented in this preview. It is a possible later increment for discovery, pairing and small messages over BLE. The exchange described here requires the LAN. A Bluetooth channel without Wi-Fi needs tests on Windows drivers and adapters and on Android/iPhone devices, with measured speed and consumption.

Sources: [Android BLE](https://developer.android.com/develop/connectivity/bluetooth/ble/ble-overview), [Apple Core Bluetooth](https://developer.apple.com/documentation/corebluetooth), [Windows GATT server](https://learn.microsoft.com/en-us/windows/apps/develop/devices-sensors/gatt-server).

## Contract v1

QR: `notchlite://pair?v=1&host=<private IPv4>&port=<port>&pin=<SHA256 DER hex>&secret=<256 bit hex>`.

HTTPS, Content-Length, no redirect/Transfer-Encoding, one connection per request. Header at most 16 KiB, JSON incoming to the PC at most 8 KiB.

| Endpoint | Authorisation / result |
|---|---|
| POST /v1/pair | JSON secret,name; returns id,pollToken,code |
| GET /v1/pair/{id} | Bearer pollToken; pending/approved/denied/expired, session token only after approval |
| GET /v1/state | Bearer session; current state and offers |
| POST /v1/offers | Bearer session, JSON name,size; ID of the incoming offer |
| PUT /v1/incoming/{id} | Bearer session, raw file of the exact size; only after consent on the PC |
| GET /v1/outgoing/{id} | Bearer session; file explicitly offered by the PC |
| POST /v1/outgoing/{id}/done | Bearer session; confirms download and save |
| DELETE /v1/transfers/{id} | Bearer session; cancels the exact offer |

Real tests are still needed for the scanner, iOS local network consent, firewall, two-way exchange, suspension and network changes, disk errors, rendering/DPI and RAM/CPU. Synthetic tests do not replace them.
