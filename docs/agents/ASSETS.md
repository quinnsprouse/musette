# Assets

This page records the bundled assets, their sources, and licenses. When you replace an asset, replace its license and update this record.

## Fonts

`assets/fonts/` holds Open Runde Regular, Medium, and Bold, version 1.001, from lauridskern/open-runde at revision `3e7ed7f3cdfa5523766db7e430066472615fc935`. They use the SIL Open Font License 1.1 in `assets/fonts/LICENSE.txt`. `FONT_FILES` embeds the three files in the binary, so no font is installed or downloaded.

## Icons

`assets/icons/sources.json` records the source of each SVG in `assets/icons/`. The Hugeicons SVGs are Stroke Rounded, version 4.3.5, under the MIT license in `assets/icons/LICENSE.txt`. Each entry names the icon in that set. Icons from the Pierre set, `@pierre/icons` version 2.0.0-beta.6, use the Apache License 2.0 in `assets/icons/LICENSE-pierre.txt`. The others were drawn for Spur and use the repository's `LICENSE`. For an icon from another set, add that set's license and copy it into the bundle in `scripts/bundle.mjs`. `build.rs` converts each SVG to a static in `ui::icons`, scaled by its view box. For example, `pin-filled.svg` becomes `PIN_FILLED`. The build fails if `sources.json` omits an SVG. Icons use token colors.

## App icon

The bundle uses `assets/app-icon/AppIcon.icns`. `AppIcon.png` is the same artwork at 1024 by 1024 pixels. The artwork was made for Spur and uses the repository's `LICENSE`. To change the icon, replace both files, keep their names, and record the new artwork's source and license here.

## Licenses in the bundle

`cargo xtask bundle` copies `assets/fonts/LICENSE.txt`, `assets/icons/LICENSE.txt`, `assets/icons/LICENSE-pierre.txt`, and the repository's `LICENSE` into the app's `Contents/Resources/Licenses/`, as defined in `scripts/bundle.mjs`. For a new font, replace `assets/fonts/LICENSE.txt` without renaming it. Bundle only assets the app uses.
