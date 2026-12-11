# Shipping

`app.json` holds the app's display name, identifier, version, minimum macOS version, and category. `build.rs` uses the name and identifier for `spur::TITLE` and `spur::IDENTIFIER`. `version-match` requires the workspace version to match `app.json`. The executable stays `spur`, the package name the code imports, whatever `app.json` calls the app.

`cargo xtask bundle` builds the `dist` profile into a signed `target/bundle/<Name>.app`, a zip, and a disk image, with the app icon and license notices for the fonts, icons, and app. The disk image, `<Name>-<version>.dmg`, holds the app beside a link to Applications, in a window Finder lays out from [the files in `assets/disk-image/`](ASSETS.md#disk-image-window). It is the file a person downloads; the zip is for notarizing and the update feed.

- It builds for this Mac's architecture only. An Apple silicon build is not a universal binary, so don't claim Intel support without building and testing that target.
- Without `SPUR_SIGN_IDENTITY`, the bundle is signed ad hoc for use on this Mac, with no hardened runtime and no entitlements, and the disk image is unsigned. macOS forgets the Bluetooth and Documents permissions each time an ad hoc build changes. On another Mac, Gatekeeper blocks the first open of an ad hoc build until the person chooses Open Anyway in System Settings, under Privacy & Security.
- With `SPUR_SIGN_IDENTITY` set, the disk image is signed too, and the bundle is signed with the hardened runtime and the entitlements in `assets/app.entitlements`, which allow Bluetooth. It asks Apple's server for a secure timestamp only when Apple issued the identity, because the server may refuse a self-made certificate. A self-made certificate keeps the permissions across rebuilds but can't be notarized.
- `Info.plist` carries `NSBluetoothAlwaysUsageDescription` and `NSDocumentsFolderUsageDescription`, set in `scripts/bundle.mjs`. macOS ends an app that uses Bluetooth without the first, so the app starts Bluetooth only when its bundle has that key. `scripts/test-bundle.mjs` checks the plist, the entitlements, the license files, and the signing arguments without building or signing.

## Where data lives

- Preferences and data share the folder `rune::prefs::Prefs` uses for the identifier, described in [Rune](RUNE.md#menus-shortcuts-and-preferences). It holds `prefs.json` and any file a screen's store saves. `cargo run` and the bundled app use the same folder because both read the identifier from `app.json`.
- A new identifier starts with an empty folder and default preferences, so the FTP and zones reset. The old folder stays in place, so existing installs lose access to their data unless your app moves it.

## Before you ship outside your Mac

1. Set your identifier and version in `app.json`. Replace the app icon using [Assets](ASSETS.md).
2. Add the license notices your Rust dependencies require. The bundle includes only those for the fonts, icons, and app.
3. Run `cargo xtask bundle` with `SPUR_SIGN_IDENTITY` set to your Developer ID Application identity from your keychain.
4. Submit the disk image with `xcrun notarytool submit <dmg> --keychain-profile <profile> --wait`. One accepted submission covers the image and the app inside it.
5. Staple the accepted ticket to both with `xcrun stapler staple <dmg>` and `xcrun stapler staple <app>`. Validate each with `xcrun stapler validate`, then zip the app again with `ditto -c -k --keepParent <app> <zip>`.
6. Test a quarantined download on a clean Mac running a supported macOS. Check launch, quit, appearance, input, and accessibility.

The kit doesn't notarize or publish the app.

## Release

The site's Download button opens the [latest release's disk image](https://github.com/quinnsprouse/musette/releases/latest/download/Musette.dmg), so every release must carry a disk image named exactly Musette.dmg.

The site also reads its version and its whole changelog from the releases here, so nothing on the site is edited for a release. Its changelog shows each release's opening paragraph and the list under the first heading of the notes. Write the notes in that shape and keep them short: one sentence that says what the release is, then, for a release with features, a heading with a list that gives each feature one short sentence. A small release is one line and no list, such as "Bug fixes and performance improvements." End with the one line that says how to install. Leave out advice, long explanations and step-by-step install instructions.

1. Set the version in `app.json` and the workspace, and run `cargo xtask bundle --notes=<file>` with `SPUR_SIGN_IDENTITY` set. The file holds a line or two of plain text that says what is new; it goes into latest.json, the feed the pill's update notice reads. Notarize and staple the result, and make the zip again from the stapled app, because the zip is what every installed Musette updates itself from and an app that is not notarized is refused:

   ```sh
   rm target/bundle/Musette-<version>.zip
   ditto -c -k --keepParent target/bundle/Musette.app target/bundle/Musette-<version>.zip
   ```

2. Copy the disk image to that name and publish it with the zip, which must keep the name the bundle gave it:

   ```sh
   cp target/bundle/Musette-<version>.dmg Musette.dmg
   gh release create v<version> Musette.dmg target/bundle/Musette-<version>.zip --title "Musette <version>" --notes-file <notes>
   ```

3. Upload the feed last, so no app is offered a download that is not there yet:

   ```sh
   gh release upload v<version> target/bundle/latest.json
   ```

   From then on every Musette from 0.5.0 offers the new version in its pill within a day, or at once on its next launch. From 0.6.0, Update installs it in place and opens it. Versions 0.5.0 and 0.5.1 open the disk image's download instead.
4. Download from the link above and open the image to check it. Then check the update itself: run a signed copy with a lower version, press Update in its pill, and see it open again as the new version.

Releases from 0.3.1 are signed with the Developer ID Application identity of Quinn Sprouse, team Z35ZD6FP33, and notarized with the keychain profile named musette-notary, following the steps in [Before you ship outside your Mac](#before-you-ship-outside-your-mac). Both live in the login keychain of the Mac that makes the release. A release that is not notarized must say in its notes and on the site that macOS blocks the first open and how to allow it.

## Updates

The app tells a person that a newer version exists and, when they choose Update, installs it in place and opens it. [Updates in the architecture guide](ARCHITECTURE.md#updates) says what it checks first.

1. Add `updates` to `app.json`:

   ```json
   "updates": {
     "feed": "https://example.com/spur/latest.json",
     "download": "https://example.com/spur/Spur-{version}.dmg",
     "archive": "https://example.com/spur/Spur-{version}.zip"
   }
   ```

   The app reads `feed`. `download` is the page or file a person can fetch by hand, and `archive` is where each release's zip will be, the one the app installs by itself. Each has `{version}` in place of the version, and all three must be HTTPS. `archive` is optional: without it, Update opens `download` in the browser. Without `updates`, the app never checks and has no Check for Updates menu item.
2. Run `cargo xtask bundle --notes=<file>`. Beside the zip, it writes a file named latest.json with the version, both addresses, and the notes from that file.
3. After notarizing, publish the files at both addresses, and then latest.json at the feed address. In the other order, an app that reads the feed offers a version that isn't there yet.

The app installs only a zip that holds one app with its own identifier, signed by its own Developer ID team, notarized, and at the version the feed named. A build signed ad hoc, as a bundle made without `SPUR_SIGN_IDENTITY` is, can't replace itself and opens `download` instead.

The feed's address may redirect to the file, as the latest/download link of a GitHub release does. Each hop must be HTTPS. The app ignores feed fields it doesn't know, so a later feed can carry more.
