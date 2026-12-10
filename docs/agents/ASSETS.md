# Assets

This page records the bundled assets, their sources, and licenses. When you replace an asset, replace its license and update this record.

## Fonts

`assets/fonts/` holds Open Runde Regular, Medium, and Bold, version 1.001, from lauridskern/open-runde at revision `3e7ed7f3cdfa5523766db7e430066472615fc935`. They use the SIL Open Font License 1.1 in `assets/fonts/LICENSE.txt`. `FONT_FILES` embeds the three files in the binary, so no font is installed or downloaded.

The three files are subsets. Each keeps 1,248 of the source's 2,512 characters: every Latin letter (Basic Latin to Latin Extended-B, and Latin Extended Additional), the combining marks, and punctuation, currency, fractions, arrows and mathematical signs. It leaves out Greek, Cyrillic, the phonetic letters and the private-use glyphs, which takes each file from about 315 KB to about 160 KB. Rune draws a character the files lack in a system font, as it always has for Chinese, Japanese and Korean.

To add a character, make the subsets again from the source files at that revision, with HarfBuzz 15 or later:

```sh
hb-subset <source>.otf --unicodes='U+0000-024F,U+02B0-036F,U+1E00-1EFF,U+2000-22FF' --layout-features='*' --layout-scripts='*' --name-IDs='*' --name-languages='*' -o <subset>.otf
```

A subset must shape and draw its characters exactly as the source does. Check that `cargo xtask look` writes the same PNGs before and after.

## Icons

`assets/icons/sources.json` records the source of each SVG in `assets/icons/`. The Hugeicons SVGs are Stroke Rounded, version 4.3.5, under the MIT license in `assets/icons/LICENSE.txt`. Each entry names the icon in that set. Icons from the Pierre set, `@pierre/icons` version 2.0.0-beta.6, use the Apache License 2.0 in `assets/icons/LICENSE-pierre.txt`. The others were drawn for Spur and use the repository's `LICENSE`. For an icon from another set, add that set's license and copy it into the bundle in `scripts/bundle.mjs`. `build.rs` converts each SVG to a static in `ui::icons`, scaled by its view box. For example, `pin-filled.svg` becomes `PIN_FILLED`. The build fails if `sources.json` omits an SVG. Icons use token colors.

## App icon

The bundle uses `assets/app-icon/AppIcon.icns`. `AppIcon.png` is the same artwork at 1024 by 1024 pixels. The artwork is Musette's flame, the mark the site and the menu bar use, on a dark tile. It was drawn for Musette and uses the repository's `LICENSE`. `scripts/app-icon.swift` draws it, at every size the icon file holds, so no size is a scaled copy.

To change the icon, edit that script and make both files again:

```sh
swiftc -O scripts/app-icon.swift -o /tmp/app-icon
/tmp/app-icon /tmp/musette-icon
iconutil -c icns /tmp/musette-icon/AppIcon.iconset -o assets/app-icon/AppIcon.icns
cp /tmp/musette-icon/AppIcon.png assets/app-icon/AppIcon.png
```

Keep the two files' names. For artwork from elsewhere, record its source and license here.

## Licenses in the bundle

`cargo xtask bundle` copies `assets/fonts/LICENSE.txt`, `assets/icons/LICENSE.txt`, `assets/icons/LICENSE-pierre.txt`, and the repository's `LICENSE` into the app's `Contents/Resources/Licenses/`, as defined in `scripts/bundle.mjs`. For a new font, replace `assets/fonts/LICENSE.txt` without renaming it. Bundle only assets the app uses.
