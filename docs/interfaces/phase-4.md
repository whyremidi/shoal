# Phase 4 interfaces

These types are the Phase 4 contract. Phase 1, Phase 2, and Phase 3 commands, JSON, project layout, and the starter scene stay the same. A Phase 1 project still verifies and exports to the same bytes. Phase 2 pointer `drive` still reports the same hit. Phase 3 keyboard and gamepad `drive` lines stay valid. Earlier fixtures still parse.

This issue freezes the contract. It does not author layouts, data binding, audio, or accessibility, and it does not add `data-dump`, `semantics`, or `render-audio` to the CLI. Script converters stay out of scope. AnimaScript audio stays Phase 5; `render-audio` captures timeline and event audio that Phase 4 can author.

Type keys and property keys below come from the MIT generated headers. Tracks compile against those keys. RML uses the property names, not the keys.

## `schema`

`shoal schema` keeps the Phase 1 JSON: `result.types` is an array of `{ "name", "type_key", "properties" }`. Each property is `{ "name", "key", "kind", "animatable", "bindable" }`. `--search`, `--animatable`, and `--bindable` keep working. An unknown name still returns an empty `types` array with exit 0.

Phase 4 adds the rows in this file. Lookups of `Artboard`, `NestedArtboard`, and `FocusData` return the earlier row plus the Phase 4 properties named below. Every other Phase 1, Phase 2, and Phase 3 lookup stays unchanged, including `schema Shape --bindable`. After Phase 4, layout, view-model, audio, event, focus, and semantic types listed here are authorable names.

These earlier rows gain Phase 4 properties:

| Type | Earlier phase | Added properties |
| --- | --- | --- |
| `Artboard` | Phase 1 | `style` 494, `clip` 196, `fractionalWidth` 706, `fractionalHeight` 707, `viewModel` 583 |
| `NestedArtboard` | Phase 2 | `isStateful` 1014 |
| `FocusData` | Phase 3 | `canTouch` 954, `canTraverse` 955, `edgeBehavior` 956 |

`FocusData` keeps `canFocus` 953. `Artboard` width and height stay the Phase 1 properties. A shape, text, or image participates in a parent layout through a `LayoutParticipant` child. Those earlier rows do not gain layout properties. A lookup that names none of `Artboard`, `NestedArtboard`, or `FocusData` returns the same row it returned before Phase 4.

Unknown types and attributes stay warnings. They are not dropped silently. A Phase 3 project that names none of these types still verifies.

## RML types

View models, enums, and converters sit beside artboards as root elements, the same way assets do. A fragment still has no `Backboard`. Names resolve inside one project, including across split `scene/*.rml` files.

### Layout

Containers: `LayoutComponent`, `LayoutComponentStyle`, `LayoutSizingStyle`, `LayoutNodeStyle`, `LayoutParticipant`.

An `Artboard` is a layout container. It may name its style with `style`. A `LayoutComponent` names its style the same way. If a layout container omits the style, the compiler writes a `LayoutComponentStyle`.

`LayoutComponent` uses `clip`, `width`, `height`, `fractionalWidth`, and `fractionalHeight`. `LayoutComponentStyle` uses `layoutType` (`row`, `column`, `grid`, `stack`), `flexDirection` (`row`, `column`, `rowReverse`, `columnReverse`), `flexWrap` (`noWrap`, `wrap`, `wrapReverse`), `direction` (`inherit`, `ltr`, `rtl`), `layoutAlignment` (`topLeft`, `topCenter`, `topRight`, `centerLeft`, `center`, `centerRight`, `bottomLeft`, `bottomCenter`, `bottomRight`, `spaceBetweenStart`, `spaceBetweenCenter`, `spaceBetweenEnd`), padding, margin, gap, border, position, `positionType` (`relative`, `absolute`), corner radius, `animationStyle` (`none`, `inherit`, `custom`), `interpolation` (`hold`, `linear`, `cubic`, `elastic`), `interpolationTime`, and `interpolator`.

`LayoutSizingStyle` uses `layoutWidthScaleType` and `layoutHeightScaleType` (`fixed`, `fill`, `hug`), `widthUnits`, `heightUnits`, min and max size, and `hugUnbounded`. `LayoutNodeStyle` is the style a shape, text, or image uses when it participates in a parent layout. `LayoutParticipant` marks that participation.

Component leaves: `NestedArtboardLayout`, `NestedArtboardLeaf`, `ArtboardComponentList`, `ArtboardComponentListOverride`, `ArtboardListMapRule`, `ForegroundLayoutDrawable`.

A nested artboard in layout mode is `NestedArtboardLayout` and uses `instanceWidth`, `instanceHeight`, and the matching scale types. A leaf uses `fit` (`fill`, `contain`, `cover`, `fitWidth`, `fitHeight`, `none`, `scaleDown`, `layout`) and `fitToLayoutParent`. Fit mode `layout` is the runtime layout fit. `NestedArtboard`, `NestedArtboardLayout`, and `NestedArtboardLeaf` share `isStateful` key 1014. An artboard list is `ArtboardComponentList` and names its list with `listSource`. `ArtboardListMapRule` maps a view model to an artboard. `ListPath` names its list with `listSource`.

Scrolling: `ScrollConstraint`, `ScrollBarConstraint`, `ScrollPhysics`, `ClampedScrollPhysics`, `ElasticScrollPhysics`, `DraggableConstraint`. A scroll constraint uses `scrollOffsetX`, `scrollOffsetY`, `scrollPercentX`, `scrollPercentY`, `snap`, `physics`, `virtualize`, `infinite`, and `interactive`. A scroll bar names its constraint with `scrollConstraint`.

Layout animation keys the same style properties a timeline can already key on other objects. `direction` `rtl` is the right-to-left layout row.

### Data binding

View models: `ViewModel`, `ViewModelInstance`, `ViewModelPropertyNumber`, `ViewModelPropertyString`, `ViewModelPropertyBoolean`, `ViewModelPropertyColor`, `ViewModelPropertyTrigger`, `ViewModelPropertyEnum`, `ViewModelPropertyEnumCustom`, `ViewModelPropertyList`, `ViewModelPropertyViewModel`, `ViewModelPropertyArtboard`, `ViewModelPropertyAssetImage`, `ViewModelPropertyAssetFont`, `ViewModelPropertyAssetBlob`, `ViewModelPropertySymbolListIndex`.

Instance values: `ViewModelInstanceNumber`, `ViewModelInstanceString`, `ViewModelInstanceBoolean`, `ViewModelInstanceColor`, `ViewModelInstanceTrigger`, `ViewModelInstanceEnum`, `ViewModelInstanceList`, `ViewModelInstanceListItem`, `ViewModelInstanceViewModel`, `ViewModelInstanceArtboard`, `ViewModelInstanceAssetImage`, `ViewModelInstanceAssetFont`, `ViewModelInstanceAssetBlob`, `ViewModelInstanceSymbolListIndex`.

Enums: `DataEnum`, `DataEnumCustom`, `DataEnumValue`.

An `Artboard` names its view model with `viewModel`. A `ViewModel` may set `viewModelType` to `global`. A global view model is not bound to one artboard. Bindings to it are relative. A `ViewModelInstance` names its view model with `viewModel`. Property and instance `name` is the bind path segment. Instance values use `propertyValue`, except a trigger, which fires and stores no durable value. An enum property names its enum with `enum`. A nested view-model property names the nested model with `viewModel`. A list item names `viewModel` and `viewModelInstance`.

A stateful component is a nested artboard with `isStateful` true. The nested artboard keeps its own view-model instance. Authoring may place a `ViewModelInstance` child on that nested artboard. Exposed inputs and outputs live on the source artboard's view-model properties. `componentProps` key 957 stores that direction in bits 0 and 1: `none` 0, `input` 1, `output` 2, `both` 3.

Binds: `DataBind`, `DataBindContext`, `DataBindPath`. A bind names the target property with `property`, the source path with `path`, and an optional converter with `converter`. `direction` is `toTarget`, `toSource`, or `twoWay`. `twoWay` may set `prefer` to `source` or `target`. `once` applies the value a single time. `relative` searches by property name from the closest view model. An absolute bind follows the authored path. `DataBindPath` stores that path and `isRelative`.

Property groups: `CustomPropertyGroup`, `CustomPropertyNumber`, `CustomPropertyString`, `CustomPropertyBoolean`, `CustomPropertyColor`, `CustomPropertyTrigger`, `CustomPropertyEnum`. A group sits on an artboard object. Its children are local values that can be keyed and bound.

Converters, except script converters: `DataConverterStringPad`, `DataConverterStringTrim`, `DataConverterToString`, `DataConverterStringRemoveZeros`, `DataConverterStringTemplate`, `DataConverterRounder`, `DataConverterOperation`, `DataConverterOperationValue`, `DataConverterRangeMapper`, `DataConverterInterpolator`, `DataConverterFormula`, `DataConverterToNumber`, `DataConverterBooleanNegate`, `DataConverterNumberToList`, `DataConverterListToLength`, `DataConverterTrigger`, `DataConverterGroup`, `DataConverterGroupItem`.

Pad uses `length`, `text`, and `padType` (`start`, `end`). Trim uses `trimType` (`start`, `end`, `all`). Convert to string uses `decimals` and `colorFormat`. Round uses `decimals`. Calculate uses `operationType` and an operation value. Range map uses `minInput`, `maxInput`, `minOutput`, `maxOutput`, clamp, reverse, and modulo flags, plus `interpolator`. Interpolator uses `duration` and `interpolator`. Number to list names `viewModel`. A converter group runs its items in authored order.

A string template stores its arguments as children: `StringTemplateArgument` 156, `StringTemplateArgumentString` 157, and `StringTemplateArgumentNumber` 176. A string argument writes `propertyValue`. A number argument writes `propertyValue`. Argument `name` is the template placeholder.

A formula stores its expression as formula tokens in authored order. Formula uses `randomMode` (`once`, `sourceChange`, `always`). Token rows:

| Type | type_key | Role |
| --- | --- | --- |
| `FormulaToken` | 537 | token base |
| `FormulaTokenArgumentSeparator` | 538 | argument separator |
| `FormulaTokenParenthesis` | 539 | parenthesis base |
| `FormulaTokenParenthesisClose` | 540 | closing parenthesis |
| `FormulaTokenOperation` | 541 | operation, with `operationType` |
| `FormulaTokenFunction` | 542 | function, with `functionType` |
| `FormulaTokenValue` | 543 | literal, with `operationValue` |
| `FormulaTokenParenthesisOpen` | 544 | opening parenthesis |
| `FormulaTokenInput` | 545 | converter input |

Listeners and conditions: `ListenerInputTypeViewModel`, `ListenerViewModelChange`, `TransitionViewModelCondition`. A view-model listener names the watched path. Scripted listener actions stay Phase 5.

An authored `ListenerViewModelChange` writes a typed bindable property child. That child is the value the action applies. A `DataBind` on that bindable property names the view-model path. Object property binds still write `DataBind` on the artboard object. Typed bindable rows are `BindableProperty` 9, `BindablePropertyString` 471, `BindablePropertyBoolean` 472, `BindablePropertyNumber` 473, `BindablePropertyEnum` 474, `BindablePropertyColor` 475, `BindablePropertyTrigger` 503, `BindablePropertyInteger` 567, `BindablePropertyAsset` 588, `BindablePropertyList` 590, `BindablePropertyId` 596, `BindablePropertyArtboard` 597, and `BindablePropertyViewModel` 662.

`TransitionViewModelCondition` 482 stores left and right comparator children and compares them with `opValue`. The left child is usually `TransitionPropertyViewModelComparator` 479, which holds a typed bindable property bound to a view-model path. The right child is another property comparator or a value comparator matching the compared type: `TransitionValueBooleanComparator` 481, `TransitionValueColorComparator` 483, `TransitionValueNumberComparator` 484, `TransitionValueEnumComparator` 485, `TransitionValueStringComparator` 486, `TransitionValueTriggerComparator` 505, `TransitionValueAssetComparator` 602, and `TransitionValueArtboardComparator` 630. A value comparator writes `value`.

Reduced motion is an ordinary bound property, commonly a boolean such as `prefersReducedMotion`. The runtime does not apply reduced motion on its own. Deprecated nested text setters stay preserved on import. New work binds a string to a text run.

### Audio and events

Assets: `AudioAsset`, `BlobAsset`. `AudioAsset` is a file asset for MP3, WAV, or FLAC, with `volume`. A clip is an `AudioAsset` whose bytes are the clipped range. `BlobAsset` stores a custom file. Embedded export writes the bytes. Referenced export omits them, the same way a Phase 2 image does. A hosted CDN uuid stays preserved and reported. This stack does not fetch the CDN.

Events: `Event`, `OpenUrlEvent`, `AudioEvent`. `Event` may carry custom property children. `OpenUrlEvent` uses `url` and `target` (`blank`, `self`). `AudioEvent` names its sound with `asset`. Deprecated runtime event listening stays preserved and still plays. `ListenerFireEvent` and `ListenerInputTypeEvent` keep the Phase 3 `event` name.

### Accessibility and focus

Semantics: `SemanticData`, `ListenerInputTypeSemantic`, `SemanticInput`.

`SemanticData` is a child of its target. It uses `role` (`none`, `button`, `link`, `checkbox`, `switchControl`, `slider`, `textField`, `text`, `image`, `group`, `list`, `listItem`, `tab`, `tabList`, `dialog`, `alertDialog`, `radioGroup`, `radioButton`), `label`, `value`, `hint`, `headingLevel`, trait flags, and state flags. Traits are `expandable`, `selectable`, `checkable`, `toggleable`, `requirable`, `enablable`, and `focusable`. States are `expanded`, `selected`, `checked` (`unchecked`, `checked`, `mixed`), `toggled`, `required`, `disabled`, `focused`, `hidden`, `liveRegion`, `readOnly`, `modal`, `obscured`, and `multiline`. A semantic listener uses `ListenerInputTypeSemantic` and `SemanticInput` with `actionType` `tap`, `increase`, or `decrease`.

Focus: `FocusData`, `FocusActionTarget`, `FocusActionTraversal`, `FocusActionClear`, `TransitionFocusCondition`. Phase 3 `FocusData` stays the playback attachment keyboard and gamepad listeners require. Phase 4 authors `canFocus`, `canTouch`, `canTraverse`, and `edgeBehavior` (`parentScope`, `closedLoop`, `stop`). A target action names `target`. A traversal action uses `traversalKind` (`next`, `previous`, `up`, `down`, `left`, `right`). Clear removes focus. `TransitionFocusCondition` type key 1038 tests whether a component holds focus. The right comparator is `TransitionPropertyComponentComparator` 667 and names that component. The left side is the current focus.

## Name references

Phase 3 name references stay. Phase 4 adds:

| Attribute | On | Resolves to |
| --- | --- | --- |
| `style` | `Artboard`, `LayoutComponent` | `LayoutComponentStyle` or `LayoutNodeStyle` |
| `interpolator` | `LayoutComponentStyle`, converters | interpolator |
| `physics` | `ScrollConstraint` | scroll physics |
| `scrollConstraint` | `ScrollBarConstraint` | `ScrollConstraint` |
| `viewModel` | `Artboard`, `ViewModelInstance`, `ViewModelPropertyViewModel`, `ViewModelInstanceListItem`, `ArtboardListMapRule`, `DataConverterNumberToList` | `ViewModel` |
| `viewModelInstance` | `ViewModelInstanceListItem` | `ViewModelInstance` |
| `enum` | `ViewModelPropertyEnumCustom` | `DataEnum` |
| `path` | `DataBind`, `DataBindContext`, `ListenerInputTypeViewModel` | view-model property path |
| `converter` | `DataBind`, `DataConverterGroupItem` | converter or converter group |
| `property` | `DataBind` | target property name |
| `listSource` | `ArtboardComponentList`, `ListPath` | list property |
| `artboard` | `NestedArtboardLayout`, `NestedArtboardLeaf`, `ArtboardListMapRule`, `ArtboardComponentListOverride` | artboard name |
| `asset` | `AudioEvent`, audio and blob authoring | audio or blob asset file |
| `event` | `ListenerFireEvent`, `ListenerInputTypeEvent` | event object |
| `target` | `FocusActionTarget`, `SemanticData` | artboard object |

View-model properties use authored order. Converter group items use authored order. Layout children use authored order.

## Schema rows

Each row is a `schema` type. `type_key` is the MIT type key. Bindable and animatable flags follow the generated headers: a property the runtime marks bindable is bindable, and a property the runtime marks interpolating is animatable.

| Type | type_key |
| --- | --- |
| `LayoutComponent` | 409 |
| `LayoutComponentStyle` | 420 |
| `LayoutSizingStyle` | 1056 |
| `LayoutNodeStyle` | 1057 |
| `LayoutParticipant` | 1066 |
| `NestedArtboardLayout` | 452 |
| `NestedArtboardLeaf` | 451 |
| `ArtboardComponentList` | 559 |
| `ArtboardComponentListOverride` | 606 |
| `ArtboardListMapRule` | 648 |
| `ForegroundLayoutDrawable` | 513 |
| `ListPath` | 619 |
| `ScrollConstraint` | 521 |
| `ScrollBarConstraint` | 522 |
| `ScrollPhysics` | 523 |
| `ClampedScrollPhysics` | 524 |
| `ElasticScrollPhysics` | 525 |
| `DraggableConstraint` | 520 |
| `ViewModel` | 435 |
| `ViewModelInstance` | 437 |
| `ViewModelPropertyNumber` | 431 |
| `ViewModelPropertyString` | 443 |
| `ViewModelPropertyBoolean` | 448 |
| `ViewModelPropertyColor` | 440 |
| `ViewModelPropertyTrigger` | 502 |
| `ViewModelPropertyEnum` | 509 |
| `ViewModelPropertyEnumCustom` | 439 |
| `ViewModelPropertyList` | 434 |
| `ViewModelPropertyViewModel` | 436 |
| `ViewModelPropertyArtboard` | 598 |
| `ViewModelPropertyAssetImage` | 585 |
| `ViewModelPropertyAssetFont` | 1034 |
| `ViewModelPropertyAssetBlob` | 1043 |
| `ViewModelPropertySymbolListIndex` | 564 |
| `ViewModelInstanceNumber` | 442 |
| `ViewModelInstanceString` | 433 |
| `ViewModelInstanceBoolean` | 449 |
| `ViewModelInstanceColor` | 426 |
| `ViewModelInstanceTrigger` | 501 |
| `ViewModelInstanceEnum` | 432 |
| `ViewModelInstanceList` | 441 |
| `ViewModelInstanceListItem` | 427 |
| `ViewModelInstanceViewModel` | 444 |
| `ViewModelInstanceArtboard` | 599 |
| `ViewModelInstanceAssetImage` | 587 |
| `ViewModelInstanceAssetFont` | 1035 |
| `ViewModelInstanceAssetBlob` | 1044 |
| `ViewModelInstanceSymbolListIndex` | 566 |
| `DataEnum` | 510 |
| `DataEnumCustom` | 438 |
| `DataEnumValue` | 445 |
| `DataBind` | 446 |
| `DataBindContext` | 447 |
| `DataBindPath` | 643 |
| `CustomPropertyGroup` | 548 |
| `CustomPropertyNumber` | 127 |
| `CustomPropertyString` | 130 |
| `CustomPropertyBoolean` | 129 |
| `CustomPropertyColor` | 592 |
| `CustomPropertyTrigger` | 613 |
| `CustomPropertyEnum` | 616 |
| `DataConverterStringPad` | 530 |
| `DataConverterStringTrim` | 532 |
| `DataConverterToString` | 490 |
| `DataConverterStringRemoveZeros` | 531 |
| `DataConverterStringTemplate` | 177 |
| `DataConverterRounder` | 489 |
| `DataConverterOperation` | 516 |
| `DataConverterOperationValue` | 500 |
| `DataConverterRangeMapper` | 519 |
| `DataConverterInterpolator` | 534 |
| `DataConverterFormula` | 536 |
| `DataConverterToNumber` | 617 |
| `DataConverterBooleanNegate` | 535 |
| `DataConverterNumberToList` | 568 |
| `DataConverterListToLength` | 591 |
| `DataConverterTrigger` | 504 |
| `DataConverterGroup` | 499 |
| `DataConverterGroupItem` | 498 |
| `StringTemplateArgument` | 156 |
| `StringTemplateArgumentString` | 157 |
| `StringTemplateArgumentNumber` | 176 |
| `FormulaToken` | 537 |
| `FormulaTokenArgumentSeparator` | 538 |
| `FormulaTokenParenthesis` | 539 |
| `FormulaTokenParenthesisClose` | 540 |
| `FormulaTokenOperation` | 541 |
| `FormulaTokenFunction` | 542 |
| `FormulaTokenValue` | 543 |
| `FormulaTokenParenthesisOpen` | 544 |
| `FormulaTokenInput` | 545 |
| `BindableProperty` | 9 |
| `BindablePropertyString` | 471 |
| `BindablePropertyBoolean` | 472 |
| `BindablePropertyNumber` | 473 |
| `BindablePropertyEnum` | 474 |
| `BindablePropertyColor` | 475 |
| `BindablePropertyTrigger` | 503 |
| `BindablePropertyInteger` | 567 |
| `BindablePropertyAsset` | 588 |
| `BindablePropertyList` | 590 |
| `BindablePropertyId` | 596 |
| `BindablePropertyArtboard` | 597 |
| `BindablePropertyViewModel` | 662 |
| `ListenerInputTypeViewModel` | 660 |
| `ListenerViewModelChange` | 487 |
| `TransitionViewModelCondition` | 482 |
| `TransitionPropertyViewModelComparator` | 479 |
| `TransitionValueBooleanComparator` | 481 |
| `TransitionValueColorComparator` | 483 |
| `TransitionValueNumberComparator` | 484 |
| `TransitionValueEnumComparator` | 485 |
| `TransitionValueStringComparator` | 486 |
| `TransitionValueTriggerComparator` | 505 |
| `TransitionValueAssetComparator` | 602 |
| `TransitionValueArtboardComparator` | 630 |
| `TransitionPropertyComponentComparator` | 667 |
| `TransitionFocusCondition` | 1038 |
| `AudioAsset` | 406 |
| `BlobAsset` | 649 |
| `Event` | 128 |
| `OpenUrlEvent` | 131 |
| `AudioEvent` | 407 |
| `SemanticData` | 668 |
| `ListenerInputTypeSemantic` | 669 |
| `SemanticInput` | 670 |
| `FocusData` | 653 |
| `FocusActionTarget` | 652 |
| `FocusActionTraversal` | 672 |
| `FocusActionClear` | 1037 |

`FocusData` stays type key 653. Phase 4 adds `canTouch`, `canTraverse`, and `edgeBehavior` to that row. `NestedArtboard` stays type key 92. Phase 4 adds `isStateful` to that row and to the layout nested-artboard rows that inherit it.

Selected property keys tracks must emit:

| Type | Property | key | kind |
| --- | --- | --- | --- |
| `Artboard` | `viewModel` | 583 | id |
| `Artboard` | `style` | 494 | id |
| `Artboard` | `clip` | 196 | bool |
| `Artboard` | `fractionalWidth` | 706 | float |
| `Artboard` | `fractionalHeight` | 707 | float |
| `NestedArtboard` | `isStateful` | 1014 | bool |
| `NestedArtboardLayout` | `isStateful` | 1014 | bool |
| `NestedArtboardLeaf` | `isStateful` | 1014 | bool |
| `LayoutComponent` | `clip` | 196 | bool |
| `LayoutComponent` | `width` | 7 | float |
| `LayoutComponent` | `height` | 8 | float |
| `LayoutComponent` | `style` | 494 | id |
| `LayoutComponentStyle` | `layoutType` | 1059 | uint |
| `LayoutComponentStyle` | `flexDirection` | 598 | uint |
| `LayoutComponentStyle` | `direction` | 599 | uint |
| `LayoutComponentStyle` | `flexWrap` | 604 | uint |
| `LayoutComponentStyle` | `layoutAlignment` | 632 | uint |
| `LayoutComponentStyle` | `paddingLeft` | 512 | float |
| `LayoutComponentStyle` | `gapHorizontal` | 498 | float |
| `LayoutComponentStyle` | `gapVertical` | 499 | float |
| `LayoutComponentStyle` | `positionType` | 597 | uint |
| `LayoutComponentStyle` | `interpolator` | 591 | id |
| `LayoutSizingStyle` | `layoutWidthScaleType` | 655 | uint |
| `LayoutSizingStyle` | `layoutHeightScaleType` | 656 | uint |
| `ScrollConstraint` | `scrollOffsetX` | 759 | float |
| `ScrollConstraint` | `scrollOffsetY` | 760 | float |
| `ViewModel` | `name` | 557 | string |
| `ViewModel` | `viewModelType` | 981 | uint |
| `ViewModelPropertyNumber` | `componentProps` | 957 | uint |
| `StringTemplateArgument` | `name` | 481 | string |
| `StringTemplateArgumentString` | `propertyValue` | 482 | string |
| `StringTemplateArgumentNumber` | `propertyValue` | 483 | float |
| `FormulaTokenValue` | `operationValue` | 777 | float |
| `FormulaTokenOperation` | `operationType` | 775 | uint |
| `FormulaTokenFunction` | `functionType` | 776 | uint |
| `DataConverterFormula` | `randomMode` | 887 | uint |
| `TransitionViewModelCondition` | `opValue` | 650 | uint |
| `TransitionValueNumberComparator` | `value` | 652 | float |
| `TransitionPropertyComponentComparator` | `objectId` | 977 | id |
| `BindablePropertyNumber` | `propertyValue` | 636 | float |
| `ViewModelInstance` | `viewModel` | 566 | id |
| `ViewModelInstanceNumber` | `propertyValue` | 575 | float |
| `ViewModelInstanceString` | `propertyValue` | 561 | string |
| `ViewModelInstanceBoolean` | `propertyValue` | 593 | bool |
| `ViewModelInstanceColor` | `propertyValue` | 555 | color |
| `DataBind` | `property` | 586 | uint |
| `DataBind` | `flags` | 587 | uint |
| `DataBind` | `converter` | 660 | id |
| `DataBindContext` | `path` | 588 | bytes |
| `AudioAsset` | `volume` | 530 | float |
| `AudioEvent` | `asset` | 408 | id |
| `OpenUrlEvent` | `url` | 248 | string |
| `SemanticData` | `role` | 982 | uint |
| `SemanticData` | `label` | 983 | string |
| `SemanticData` | `value` | 984 | string |
| `SemanticData` | `hint` | 985 | string |
| `FocusData` | `canFocus` | 953 | bool |
| `FocusData` | `canTouch` | 954 | bool |
| `FocusData` | `canTraverse` | 955 | bool |
| `FocusData` | `edgeBehavior` | 956 | uint |
| `SemanticInput` | `actionType` | 1010 | uint |

`DataBind` `flags` uses direction bit 0 (`toTarget` 0, `toSource` 1), two-way bit 1, once bit 2, source-to-target-first bit 3, and name-based bit 4. Every view-model property row inherits `componentProps` key 957.

## `data-dump`

```text
shoal data-dump <project-or-riv> [--artboard name] [--instance name] [--time seconds]
```

The command loads the file, binds the named artboard, or the manifest default, to the named instance or to that artboard's default instance, advances to `--time` (default 0), and writes the bound values. `--format=json` uses the Phase 1 envelope. `command` is `data-dump`.

JSON `result`:

```json
{
  "artboard": "Main",
  "viewModel": "Car",
  "instance": "Car1",
  "time": 0,
  "values": [
    { "path": "speed", "type": "number", "value": 0 },
    { "path": "name", "type": "string", "value": "Shoal" },
    { "path": "on", "type": "boolean", "value": false },
    { "path": "paint", "type": "color", "value": "FF3366FF" },
    { "path": "mode", "type": "enum", "value": "idle" },
    { "path": "team/name", "type": "string", "value": "A" },
    { "path": "items", "type": "list", "value": [{ "path": "items/0", "type": "viewModel", "value": "Item" }] },
    { "path": "thumb", "type": "image", "value": "hero.png" }
  ]
}
```

`path` is the property path from the bound instance. Nested view models use `/`. A list item path includes the index. `type` is `number`, `string`, `boolean`, `color`, `trigger`, `enum`, `image`, `font`, `blob`, `artboard`, `viewModel`, or `list`. Color is ARGB hex with no `#`. A trigger dumps as `false` until it fires in that capture, then `true`. Asset and artboard values are names. A missing artboard, instance, or view model is exit 1. A file with no view model dumps `"values": []`.

## `semantics`

```text
shoal semantics <project-or-riv> [--artboard name] [--time seconds]
```

The command enables semantics on the default state machine, advances to `--time` (default 0), and writes the accessibility tree. `command` is `semantics`.

JSON `result`:

```json
{
  "artboard": "Main",
  "time": 0,
  "root": 0,
  "nodes": [
    {
      "id": 1,
      "parentId": 0,
      "role": "button",
      "label": "Play",
      "value": "",
      "hint": "",
      "headingLevel": 0,
      "traitFlags": 64,
      "stateFlags": 0,
      "minX": 10,
      "minY": 20,
      "maxX": 80,
      "maxY": 48,
      "children": []
    }
  ]
}
```

`nodes` is pre-order. `parentId` is the parent node id. The root's parent is omitted from `nodes` when the runtime root is only a container; `root` is that id. `role` is the semantic role name. `traitFlags` and `stateFlags` use the MIT bitmasks: expandable 1, selectable 2, checkable 4, toggleable 8, requirable 16, enablable 32, focusable 64; expanded 1, selected 2, checked occupies bits 2 and 3, toggled 16, required 32, disabled 64, focused 128, hidden 256, liveRegion 512, readOnly 1024, modal 2048, obscured 4096, multiline 8192. Bounds are artboard pixels. A file with no semantic nodes returns `"nodes": []`. Hidden nodes stay out of the tree.

## `render-audio`

```text
shoal render-audio <project-or-riv> --output out.wav [--animation name] [--time seconds] [--duration seconds] [--sample-rate 48000]
```

The command advances the named animation, or the default state machine, from `--time` (default 0) for `--duration` seconds, mixes timeline and event audio, and writes a WAV. It needs no audio device. Default sample rate is 48000. Default duration is the animation duration, or 1 second when the file has a state machine and no named animation. `command` is `render-audio`.

JSON `result`:

```json
{
  "path": "out.wav",
  "sampleRate": 48000,
  "channels": 2,
  "frames": 48000,
  "duration": 1,
  "peak": 0.0
}
```

The WAV is PCM 16-bit. `channels` is 1 or 2. `peak` is the absolute maximum sample in 0 to 1. A silent capture still writes a valid WAV of the requested duration. Script audio is not mixed in Phase 4.

## `drive`

Phase 2 and Phase 3 lines stay valid. Phase 4 adds:

```text
touch down <id> <x> <y>
touch move <id> <x> <y>
touch up <id> <x> <y>
touch cancel <id> <x> <y>
semantic tap <id>
semantic increase <id>
semantic decrease <id>
semantic focus <id>
semantic clear
data set <path> <value>
data fire <path>
```

`id` is a stable touch or semantic node id. Touch coordinates are artboard pixels. A touch line goes to the default state machine the same way a pointer line does. `semantic` ids are the ids `semantics` reports. `tap`, `increase`, and `decrease` are the semantic actions. `semantic focus` requests focus on that node. `semantic clear` clears semantic focus.

`data set` writes a bound property on the default instance. `<path>` is the same path `data-dump` uses. `<value>` is a number, `true` or `false`, a string, an ARGB hex color, or an enum name. `data fire` fires a trigger. After a data line, later `time` lines see the new value.

JSON `result` stays `path`, `width`, `height`, `hit`, `hitName`, `time`. A touch line sets `hit` when that touch hits a drawable, and `hitName` is the drawable name. Pointer `hit` stays the Phase 2 hit. A script with only Phase 2 or Phase 3 lines reports the same hit it reported before.

An unknown drive line stays exit 2.

## Playback

The player host loads the default artboard, prefers the default state machine, and can send pointer, keyboard, gamepad, touch, semantic action, and data set. Fit mode `layout` sizes the artboard from the host viewport. Focus traversal follows `FocusData`. Semantics are available to `semantics` and to semantic drive lines. Audio plays through the host when a device exists; `render-audio` does not need one.

## Compatibility

- Phase 1 starter export bytes do not change.
- Phase 1 through Phase 3 fixtures still parse, verify, and export.
- `screenshot`, `sheet`, and earlier `drive` scripts keep their JSON fields.
- `schema` lookups of `Artboard`, `NestedArtboard`, and `FocusData` return the earlier row plus the Phase 4 properties listed for those types. Every other earlier lookup stays unchanged.
- Exit codes stay 0, 1, 2, and 3.
- Export stays deterministic and splash-free.
- This stack is not official Rive. It reads and writes `.riv` files that current runtimes can play.
