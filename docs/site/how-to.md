# How to

## Capture motion

Author a `LinearAnimation`, then:

```bash
rive-stack sheet demo --output sheet.png --animation slide --frames 4 --columns 4
```

## Change one color

```bash
rive-stack preview demo --set Color colorValue FF00AA00 --save
```

## Drive a pointer

```bash
rive-stack drive demo --script drive.txt --output frame.png
```

`drive.txt` lines are `time`, `pointer move`, `pointer down`, and `pointer up`.
