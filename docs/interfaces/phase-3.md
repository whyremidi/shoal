# Phase 3 interfaces

These types are the Phase 3 contract. Phase 1 and Phase 2 commands, JSON, project layout, and the starter scene stay the same. A Phase 1 project still verifies and exports to the same bytes. Phase 2 pointer `drive` still reports the same hit.

## RML types

Timelines add `CubicInterpolator`, `CubicValueInterpolator`, `ElasticInterpolator`, and `KeyFrameId`. A `KeyFrameDouble` may set `interpolation` to `hold`, `linear`, `cubic`, or `elastic`, and may name an interpolator with `interpolator`. A `KeyFrameId` names a draw target in `value` and holds that id. A `LinearAnimation` may set `workStart`, `workEnd`, and `enableWorkArea`.

State machines: `StateMachine`, `StateMachineNumber`, `StateMachineBool`, `StateMachineTrigger`, `StateMachineLayer`, `EntryState`, `AnyState`, `ExitState`, `AnimationState`, `BlendState1DInput`, `BlendAnimation1D`, `BlendStateDirect`, `BlendAnimationDirect`, `StateTransition`, `TransitionBoolCondition`, `TransitionNumberCondition`, `TransitionTriggerCondition`.

Listeners and actions: `StateMachineListener`, `ListenerInputType`, `ListenerInputTypeKeyboard`, `KeyboardInput`, `ListenerInputTypeGamepad`, `GamepadInput`, `ListenerInputTypeEvent`, `ListenerBoolChange`, `ListenerNumberChange`, `ListenerTriggerChange`, `ListenerAlignTarget`, `ListenerFireEvent`.

Rigging: `RootBone`, `Bone`, `Skin`, `Tendon`, `Weight`, `IKConstraint`, `DistanceConstraint`, `TransformConstraint`, `TranslationConstraint`, `ScaleConstraint`, `RotationConstraint`, `FollowPathConstraint`, `Mesh`, `MeshVertex`, `Joystick`.

Nested playback: `NestedLinearAnimation`, `NestedStateMachine`.

Events and focus used by listeners: `Event`, `FocusData`. A keyboard or gamepad listener needs `FocusData` on its target. Full focus and semantics stay Phase 4. `FocusData` here is the playback attachment those listeners require.

`shoal schema <Type> --format=json` lists each type named above.

Unknown types and attributes stay warnings.

## Name references

| Attribute | On | Resolves to |
| --- | --- | --- |
| `object` | `KeyedObject` | animated object |
| `interpolator` | `KeyFrameDouble`, `StateTransition` | interpolator on the same artboard |
| `defaultStateMachine` | `Artboard` | state machine index |
| `animation` | `AnimationState`, `BlendAnimation1D`, `BlendAnimationDirect`, `NestedLinearAnimation` | animation index |
| `to` | `StateTransition` | state index on the same layer |
| `input` | conditions, listener input changes, `BlendState1DInput` | state machine input index |
| `target` | `StateMachineListener`, constraints, `ListenerAlignTarget`, `Joystick` | artboard object |
| `bone` | `Tendon` | bone |
| `event` | `ListenerFireEvent`, `ListenerInputTypeEvent` | event object |
| `xAnimation`, `yAnimation` | `Joystick` | animation index |
| `artboard` | `NestedArtboard` | artboard name |

State machine inputs use the order they are written. Layer states use the order they are written, and a layer needs an `EntryState`. If a layer omits entry, any, or exit, the compiler writes the missing state. Constraint children stay in authored order.

## Keyed properties

Phase 2 names stay: `x`, `y`, `rotation`, `scaleX`, `scaleY`, `opacity`, `width`, `height`. Phase 3 also keys `length`, `drawableFlags`, and `drawTargetId`. `drawOrder` is the same keyed property as `drawTargetId`.

## Interpolation

`hold` writes interpolation type 0. `linear` writes type 1 and no interpolator. `cubic` and `elastic` write a non-hold type and the interpolator object id. A cubic interpolator uses `x1`, `y1`, `x2`, and `y2`. An elastic interpolator uses `easing` (`easeIn`, `easeOut`, `easeInOut`), `amplitude`, and `period`.

## `drive`

Phase 2 lines stay valid:

```text
time <seconds>
pointer move <x> <y>
pointer down <x> <y>
pointer up <x> <y>
```

Phase 3 adds:

```text
key down|up <name> [shift|ctrl|alt|meta]
gamepad connect <device>
gamepad button <device> <index> down|up
gamepad axis <device> <index> <value>
gamepad disconnect <device>
```

JSON `result` stays `path`, `width`, `height`, `hit`, `hitName`, `time`.

When the script does not name `--animation` and the file has a state machine, `time` advances that machine. Keyboard and gamepad lines focus the first focusable node when nothing is focused, then send the input. Pointer drive still goes to the default state machine.

## `sheet`

`--animation` still samples that timeline. When `--animation` is omitted and the file has a state machine, the sheet advances the machine across the sampled times. A Phase 2 timeline without a state machine still samples the first animation when no name is given.

## Playback

The player host loads the default artboard, prefers the default state machine, and can send pointer, keyboard, and gamepad input. Touch, semantic actions, and data set stay later phases.
