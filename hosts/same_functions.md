# Functions that belong together

No game has two script functions of the same name in the lists here. In the program, though, several numbers can lead to
one function, which looks at the number it was called with.

## Xillia (PC version)

| Function in the game | Script functions and what differs |
|---|---|
| SetGadget | 2 `set_person`, 26 `set_traction`, 80 `set_gadget`, 102 `set_gadget_independent`, 495 `set_instance`: the kind of object |
| MoveDir | 5 `move_dir`, 294 `move_dir_force`, 647 `move_dir_no_motion`: the last turns without the turning motion |
| DeleteGadget | 78 `delete_person`, 79 `delete_gadget`: no difference |
| GetColor, SetColor | 94 `get_color`, 116 `get_calc_color` (after everything that changes it), 138 `get_glow_color`; 95 `set_color`, 139 `set_glow_color` |
| SetMotion | 112 `set_motion`, 304 `set_motion_no_blend` |
| SetScope | 153 `set_scope` (polygon), 273 `set_scope_circle` |
| GetCameraCoordinate | 155 `get_camera_from`, 156 `get_camera_at`, 157 `get_camera_up` |
| GetGadgetTime | 160 to 165: of the object, its motion or its parts, each as position and as total time |
| SetGadgetTime | 342 `set_gadget_motion_time`, 343 `set_gadget_parts_time` |
| Set/GetAttachmentParameter | 168, 324, 326, 328, 860 set and 169, 325, 327, 329, 861 get: colour, position, rotation, size, matrix |
| GetAttachmentDefaultParameter | 864 colour, 921 position; 1526 and 1527 the same by item |
| IsGadget | 176 `is_gadget` (exists), 206 `is_instance_gadget`, 207 `is_original_gadget`, 208 `is_parent_gadget` |
| GetCameraMotionTime | 179 position, 180 total time |
| GetEncountSymbolParameter | 297 `get_encount_symbol_status`, 301 `get_encount_symbol_layout` |
| GetScenarioFlag | 310 upper half, 311 lower half, 1479 `get_scenario_flag` always gives 0 |
| DisableNpc, DisableEncountSymbol | 367 and 705 disable, 368 and 706 enable |
| SetMenuControlEnvironment | 402 for controls, 404 for widgets |
| Get/SetBaseRadius | 577, 579 near and 578, 580 far |
| Get/SetGadgetPriority | 673, 674 of drawing and 675, 676 of the work |
| SetConnectGadget | 677 connects, 678 disconnects |
| Dummy | 101 `create_thread`, 148 `exit`, 177 `destroy_thread`: the script engine does these itself |

## Vesperia

`_ex` is the same function with more arguments; without them it uses a fixed value.

| With `_ex` | More arguments |
|---|---|
| 206 `set_motion_ex` | two after the frames |
| 120 `set_motion_define_ex` | a number before the name |
| 302 `move_pos_ex` | speed (otherwise 1.0) |
| 566 `set_weather_ex` | time (otherwise 0) |
| 513 `info_window_ex` | a title before the text |
| 666 `select_window_ex`, 723 `number_window_ex`, 744 `add_window_string_ex` | one, one and two more strings |
| 655 `set_fs_se_ex` | the fifth argument; otherwise the fourth is used for both |
| 895 `btl_set_fix_param_ex` | two (otherwise 0, 0) |
| 414 `register_ai_ex` | a mode from 1 to 4 |
| 915 `get_gadget_arg_ex`, 910 and 911 `get_effect_2dp_string_..._ex` | which one (otherwise the first) |
| 897 `set_pos_ex` | a function of its own: takes a position and checks for collisions |

- `get_item_by_category2` (836) compares the second category of an item, `get_item_by_category` the first.
- `register_stencil_order_effect_group2` (733) registers with 1 instead of 0.
- `printf_` (18) and `printf_debug_` (20) are the same and write nothing in the released game.

## Rebirth

- `destroy_id` (4) and `destroy_id_2` (12) are the same function.
- Scripts of effects use another list with other numbers: `rebirth_effect.txt`.
