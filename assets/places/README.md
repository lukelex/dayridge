Regenerate the strips with ImageMagick and Noto Sans CJK Regular from
the repository root. The renderer scales the 60 px type to 20 px at 1080p.

```sh
sed -n 's/.*label!("\(.*\)").*/\1/p' src/dayridge/daylight/place.rs |
while IFS= read -r name; do
  magick -background none -font "$(fc-match -f '%{file}' 'Noto Sans CJK JP')" \
    -pointsize 60 -fill white "label:$name" -trim +repage -bordercolor none \
    -border 6 -channel A -evaluate multiply 0.92 +channel \
    '(' +clone -background black -shadow 85x2+0+3 ')' +swap \
    -background none -layers merge +repage -strip "PNG32:assets/places/$name.png"
done
```
