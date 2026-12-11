on run argv
  set mounted to POSIX file (item 1 of argv) as alias
  tell application "Finder"
    set image to item mounted
    open image
    set shown to container window of image
    set current view of shown to icon view
    set toolbar visible of shown to false
    set statusbar visible of shown to false
    set bounds of shown to {200, 160, 860, 592}
    set choices to icon view options of shown
    set arrangement of choices to not arranged
    set icon size of choices to 128
    set text size of choices to 13
    set background picture of choices to file ".background:background.tiff" of image
    set position of item "Musette.app" of image to {170, 176}
    set position of item "Applications" of image to {490, 176}
    update image without registering applications
    delay 2
    close shown
  end tell
end run
