#!/bin/sh
# Renders the banner (1920x600), the GitHub social preview (1920x960) and the F8 menu picture (2760x1110) from their
# HTML with headless Chrome. menu-source.html comes from the menu's own layout with made-up sample data.
# Needs the DM Sans font installed. Run from docs/branding/.
set -e
for n in banner:1280,400 social:1280,640 menu:1840,740; do
  name=${n%%:*}; size=${n#*:}
  google-chrome --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1.5 \
    --default-background-color=00000000 --window-size="$size" \
    --screenshot="$PWD/$name.png" "file://$PWD/$name-source.html" 2>/dev/null
done
