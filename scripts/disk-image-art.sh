#!/bin/zsh
set -e
here="${0:A:h}/../assets/disk-image"
chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
work="$(mktemp -d /tmp/musette-disk-image.XXXXXX)"
shot() {
  "$chrome" --headless=new --user-data-dir="$work/profile" --no-first-run --no-default-browser-check \
    --disable-gpu --hide-scrollbars --allow-file-access-from-files \
    --force-device-scale-factor="$2" --window-size=660,400 \
    --virtual-time-budget=4000 --screenshot="$work/$1" "file://$here/background.html" >/dev/null 2>&1
}
shot background.png 1
shot background@2x.png 2
tiffutil -cathidpicheck "$work/background.png" "$work/background@2x.png" -out "$here/background.tiff"
echo "$work"
