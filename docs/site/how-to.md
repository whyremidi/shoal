# How to

## Capture motion

Author a `LinearAnimation`, then:

```bash
shoal sheet demo --output sheet.png --animation slide --frames 4 --columns 4
```

## Change one color

```bash
shoal preview demo --set Color colorValue FF00AA00 --save
```

## Drive a pointer

```bash
shoal drive demo --script drive.txt --output frame.png
```

`drive.txt` lines are `time`, `pointer move`, `pointer down`, and `pointer up`. A click listener fires on pointer up.

## Drive a key or a gamepad

```text
key down space
time 0.3
```

```text
gamepad connect 0
gamepad button 0 0 down
time 0.3
```

The listener target needs `FocusData`. When `--animation` is omitted and the file has a state machine, `time` advances that machine.
