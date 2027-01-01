# Functions of the scripts: Tales of Vesperia

Made by `tools/function_docs.py`; change `hosts/signatures.txt` or `hosts/arguments.txt` instead of this file.

- **(guess)**: the name is only concluded from what the scripts pass. Without it, it comes from the game's code
  or from what the function is known to do.
- **[argument]**, **optional**: some calls leave it out.
- **often**: the most common numbers in the scripts. **unknown**: nothing points to a meaning.
- **address**: the script passes `&variable` or an array.

The scripts use 415 of the functions, with 767 arguments: 596 known, 32 guessed, 139 unknown.

Contents: [used functions](#used-functions), [other functions](#other-functions), [constants](#constants)

## Used functions

### print_debug

`print_debug(format, ...)`

No. 1. Called 4 times in Vesperia.

1. `format` (text): text with printf placeholders such as %d and %s
2. further arguments: the values for the placeholders in the text

### set_person

`set_person(chara, chara_def, x, y, z)`

No. 2. Called 11 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `chara_def` (text): name of the character definition
3. `x` (int): position on the x axis; often 0
4. `y` (int): height; often 0
5. `z` (int): position on the z axis; often 0

### set_param

`set_param(chara, chara_param, value)`

No. 4. Called 235 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `chara_param` (int): chara param; one of [CHARA_PARAM](#constants-of-chara_param)
3. `value` (int): depends on argument 2; often 1, 0, 100, -180, -90, 180

### set_motion

`set_motion(chara, motion_name)`

No. 5. Called 22 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `motion_name` (text): name of the motion

### set_pos

`set_pos(chara, x, y, z)`

No. 6. Called 13 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `x` (address of `Vec3`): position on the x axis; often 0
3. `y` (int): height; often 0, 500
4. `z` (int): position on the z axis; often 0

### get_global

`get_global()`

No. 8. Returns `void *`: global. Called 10 times in Vesperia.

### get_pad_dat

`get_pad_dat(pad)`

No. 9. Returns `u32`. Called 2 times in Vesperia.

1. `pad` (int): controller; often 0

### get_pad_new

`get_pad_new(pad)`

No. 11. Returns `u32`. Called 4 times in Vesperia.

1. `pad` (int): controller; often 1, 2, 3, 4

### create_effect

`create_effect([effect], [effect_name])`

No. 12. Returns `u32`: effect handle. Called 1,287 times in Vesperia.

1. `effect` (address): effect handle, filled in by the function; often 0; optional
2. `effect_name` (address): name of the effect; optional

### rand

`rand(max)`

No. 13. Returns `int`: random part. Called 7,429 times in Vesperia.

1. `max` (int): highest value; often 100, 10, 30, 8, 2, 4

### init_effect_param

`init_effect_param(effect, arg2)`

No. 14. Called 6 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (int): unknown; often 1, 2

### suspend

`suspend(wait, frames)`

No. 15. Called 29,064 times in Vesperia.

1. `wait` (int): what is waited for; one of [WAIT](#constants-of-wait)
2. `frames` (int): duration in frames; often 1, 0, 20, 4, 28, 30

### rand_f

`rand_f(max)`

No. 16. Returns `float`: random part. Called 422 times in Vesperia.

1. `max` (float): highest value

### get_effect_arg

`get_effect_arg()`

No. 17. Returns `int`: effect arg. Called 5,742 times in Vesperia.

### printf_

`printf_(format, ...)`

No. 18. Called 188 times in Vesperia.

1. `format` (text): text with printf placeholders such as %d and %s
2. further arguments: the values for the placeholders in the text

### sprintf_

`sprintf_(text, format, ...)`

No. 19. Called 191 times in Vesperia.

1. `text` (address): text, filled in by the function
2. `format` (text): text with printf placeholders such as %d and %s
3. further arguments: the values for the placeholders in the text

### printf_debug_

`printf_debug_(arg1, [arg2], [arg3])`

No. 20. Called 9 times in Vesperia.

1. `arg1` (text): unknown
2. `arg2` (type unknown): unknown; optional
3. `arg3` (type unknown): unknown; optional

### init_effect_calc

`init_effect_calc(arg1, arg2, arg3)`

No. 21. Called 4 times in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 0, 1
3. `arg3` (int): unknown

### create_thread_

`create_thread_(thread, callback, ...)`

No. 25. Returns `int`: thread handle. Called 231 times in Vesperia.

1. `thread` (int): thread handle (guess); often 0
2. `callback` (int): function that is started as a thread or called later
3. further arguments: given to the started function

### get_effect_param

`get_effect_param(effect)`

No. 26. Returns `void *`. Called 833 times in Vesperia.

1. `effect` (address): effect handle

### is_effect

`is_effect(effect)`

No. 27. Called 472 times in Vesperia.

1. `effect` (address): effect handle

### delete_person

`delete_person(chara)`

No. 36. Called 59 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### get_param

`get_param(chara, chara_param)`

No. 37. Returns `int`: depends on argument 2. Called 91 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `chara_param` (int): chara param; one of [CHARA_PARAM](#constants-of-chara_param)

### fadeout

`fadeout(frames, color)`

No. 38. Called 30 times in Vesperia.

1. `frames` (int): duration in frames; often 30, 15, 0, 1, 60
2. `color` (type unknown): address of a color (r, g, b, a)

### fadein

`fadein(frames)`

No. 39. Called 54 times in Vesperia.

1. `frames` (int): duration in frames; often 15, 30

### set_env

`set_env(env, value)`

No. 40. Called 14 times in Vesperia.

1. `env` (int): env; one of [ENV](#constants-of-env)
2. `value` (int): new value; often 0, 1

### get_env

`get_env(env)`

No. 41. Called 6 times in Vesperia.

1. `env` (int): env; one of [ENV](#constants-of-env)

### get_dir_p2p

`get_dir_p2p(chara, target_chara)`

No. 43. Called 5 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `target_chara` (int): target chara; one of [CHARA](#constants-of-chara)

### set_weather

`set_weather(weather)`

No. 46. Called 3 times in Vesperia.

1. `weather` (text): weather

### get_weather

`get_weather()`

No. 47. Called 5 times in Vesperia.

### is_gamestate

`is_gamestate(game_state)`

No. 48. Called 172 times in Vesperia.

1. `game_state` (int): game state; one of [GAME_STATE](#constants-of-game_state)

### set_gadget

`set_gadget(id, model_name, x, y, z)`

No. 49. Called 12 times in Vesperia.

1. `id` (int): character or object (gadget) by its number; often 8101, 6501, 6504, 6505, 6506
2. `model_name` (address): name of the model
3. `x` (int): position on the x axis; often 100, -70
4. `y` (int): height; often 110, 140, 160, 180
5. `z` (int): position on the z axis; often -40, 0, 25, 70

### delete_gadget

`delete_gadget(id)`

No. 50. Called 5 times in Vesperia.

1. `id` (int): character or object (gadget) by its number; often 6501, 6504, 6505, 6506

### get_pos

`get_pos(pos, chara, bone, relative)`

No. 51. Called 25 times in Vesperia.

1. `pos` (address of `Vec3`): position (x, y, z)
2. `chara` (address of `Vec3`): chara, filled in by the function; one of [CHARA](#constants-of-chara)
3. `bone` (int): bone of the model; one of [BONE](#constants-of-bone)
4. `relative` (int): relative; often 0

### set_motion_define

`set_motion_define(chara, motion_define)`

No. 52. Called 2 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `motion_define` (text): motion define

### move_pos

`move_pos(chara, x, y, z, frames)`

No. 53. Called 10 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `x` (int): position on the x axis; often 300, -300, -2500
3. `y` (int): height; often 0, 2000
4. `z` (int): position on the z axis; often 0
5. `frames` (int): duration in frames; often 500, 850, 2000

### enable_motion_script

`enable_motion_script(chara, channel, enable)`

No. 56. Called 28 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `channel` (int): channel; often 0, 1
3. `enable` (int): 1 on, 0 off; often 0, 1

### start_demo

`start_demo()`

No. 57. Called 67 times in Vesperia.

### finish_demo

`finish_demo()`

No. 58. Called 74 times in Vesperia.

### btl_order_effect

`btl_order_effect(effect, effect_id, type, unit)`

No. 59. Called 1,444 times in Vesperia.

1. `effect` (address): effect handle
2. `effect_id` (int): number of the effect; often 190, 375
3. `type` (int): type; often 0
4. `unit` (int): unit in the battle

### btl_is_ready_effect

`btl_is_ready_effect(effect)`

No. 60. Called 1,425 times in Vesperia.

1. `effect` (address): effect handle

### btl_generate_effect

`btl_generate_effect(effect)`

No. 61. Called 3,035 times in Vesperia.

1. `effect` (address): effect handle

### get_effect_time

`get_effect_time(arg1)`

No. 63. Returns `float`. Called once in Vesperia.

1. `arg1` (address): unknown

### destroy_effect

`destroy_effect(effect)`

No. 64. Called 96 times in Vesperia.

1. `effect` (address): effect handle

### set_lookat

`set_lookat(chara, target_chara, bone, x, y, z)`

No. 65. Called 28 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `target_chara` (int): target chara; one of [CHARA](#constants-of-chara)
3. `bone` (int): bone of the model; one of [BONE](#constants-of-bone)
4. `x` (int): position on the x axis; often 0
5. `y` (int): height; often 0, 10, 100
6. `z` (int): position on the z axis; often 0, 1000

### set_lookat_define

`set_lookat_define(chara, lookat_define)`

No. 66. Called 2 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `lookat_define` (text): lookat define

### btl_start_magic_arts

`btl_start_magic_arts(arts)`

No. 67. Called 1,409 times in Vesperia.

1. `arts` (int): arts; often 1046, 1056, 1125, 1201, 383, 443

### btl_end_magic_arts

`btl_end_magic_arts()`

No. 68. Called 1,409 times in Vesperia.

### window_move

`window_move(window, x, y)`

No. 69. Called 24 times in Vesperia.

1. `window` (int): window; often 0, 1, 2, 3, 4, 5
2. `x` (int): position on the x axis; often 0, -270, 250, -100, -120, -20
3. `y` (int): height; often 0, 1000, -50, 230, 30

### window_time

`window_time(window, frames)`

No. 70. Called 2 times in Vesperia.

1. `window` (int): window; often 0
2. `frames` (int): duration in frames; often 20

### select_window

`select_window(window, flags, title, text)`

No. 73. Called 62 times in Vesperia.

1. `window` (int): window
2. `flags` (int): flags
3. `title` (type unknown): title above the text
4. `text` (text): text

### btl_get_chara_num

`btl_get_chara_num()`

No. 74. Returns `u32`: unit count. Called 2,935 times in Vesperia.

### btl_get_chara_no

`btl_get_chara_no(index)`

No. 75. Returns `int`: unit in the battle. Called 2,936 times in Vesperia.

1. `index` (int): index

### btl_is_chara

`btl_is_chara(unit)`

No. 76. Called 5,825 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_reset_chara_hit_list

`btl_reset_chara_hit_list(unit)`

No. 77. Called 133 times in Vesperia.

1. `unit` (int): unit in the battle

### get_string

`get_string(table_name)`

No. 81. Returns `char *`: string. Called 112 times in Vesperia.

1. `table_name` (int): table name; often 0x3aa59, 0x3aa5a, 0x3aa70

### get_effect_totaltime

`get_effect_totaltime(effect)`

No. 83. Returns `float`. Called 16 times in Vesperia.

1. `effect` (address): effect handle (guess)

### sinf

`sinf(angle)`

No. 84. Returns `float`: sin. Called 73 times in Vesperia.

1. `angle` (float): angle

### cosf

`cosf(angle)`

No. 85. Returns `float`: cos. Called 45 times in Vesperia.

1. `angle` (float): angle

### tanf

`tanf(angle)`

No. 86. Returns `float`: tan. Called once in Vesperia.

1. `angle` (float): angle

### replace_effect_texture

`replace_effect_texture(effect, arg2, arg3)`

No. 87. Called 16 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (text): unknown
3. `arg3` (text): unknown

### btl_destroy_effect

`btl_destroy_effect(effect)`

No. 89. Called 1,845 times in Vesperia.

1. `effect` (address): effect handle

### set_flag

`set_flag(flag_no, value)`

No. 97. Called 22 times in Vesperia.

1. `flag_no` (int): number of the flag; often 3544, 4075, 4049, 4057, 4067, 4068
2. `value` (int): new value; often 1

### get_flag

`get_flag(flag_no)`

No. 98. Returns `int`: flag. Called 13 times in Vesperia.

1. `flag_no` (int): number of the flag; often 631, 4011, 4067, 4077, 4080

### set_camera

`set_camera(camera_name, time)`

No. 99. Called 194 times in Vesperia.

1. `camera_name` (text): camera name
2. `time` (float): time

### set_camera_data

`set_camera_data(camera_data)`

No. 100. Called 39 times in Vesperia.

1. `camera_data` (address of `CameraData`): camera data

### set_camera_from

`set_camera_from(x, y, z)`

No. 101. Called 133 times in Vesperia.

1. `x` (int): position on the x axis; often -151, 215, 317, -195, -317, 318
2. `y` (int): height; often 8, 13, 106, 30, 40, 10
3. `z` (int): position on the z axis; often -75, -243, -357, 0, -700, 39

### set_camera_at

`set_camera_at(x, y, z)`

No. 102. Called 209 times in Vesperia.

1. `x` (int): position on the x axis; often 0, 210, 28, -143, 750, -20
2. `y` (int): height; often 144, 127, 100, 120, 145, 171
3. `z` (int): position on the z axis; often 0, -36, -30, -108, 10, 34

### set_camera_target

`set_camera_target(target)`

No. 103. Called 131 times in Vesperia.

1. `target` (int): target; often 0

### set_camera_shifttime

`set_camera_shifttime(seconds)`

No. 104. Called 239 times in Vesperia.

1. `seconds` (float): duration in seconds

### btl_set_time_stop

`btl_set_time_stop(arg1, frames)`

No. 109. Called 39 times in Vesperia.

1. `arg1` (int): unknown; often 1, 2
2. `frames` (int): duration in frames; often 0, 300

### set_camera_fov

`set_camera_fov(fov)`

No. 112. Called 114 times in Vesperia.

1. `fov` (float): field of view of the camera

### get_encount_enemy_group_id

`get_encount_enemy_group_id(index)`

No. 117. Returns `u32`. Called 2 times in Vesperia.

1. `index` (int): index; often 0

### btl_is_play_effect

`btl_is_play_effect(effect)`

No. 118. Called 91 times in Vesperia.

1. `effect` (address): effect handle

### set_motion_define_ex

`set_motion_define_ex(chara, slot, motion_define)`

No. 120. Called 20 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `slot` (int): slot; often 2, 1
3. `motion_define` (address): motion define; often 0

### close_window

`close_window(window)`

No. 124. Called 6 times in Vesperia.

1. `window` (int): window; often 0

### is_window

`is_window(window)`

No. 126. Called once in Vesperia.

1. `window` (int): window; often 0

### get_dir_v2v_direct

`get_dir_v2v_direct(x, z, x2, z2)`

No. 130. Called 2 times in Vesperia.

1. `x` (type unknown): position on the x axis
2. `z` (type unknown): position on the z axis
3. `x2` (int): x2; often 0
4. `z2` (int): z2; often 0

### get_gadget_arg

`get_gadget_arg(id)`

No. 131. Returns `void *`. Called 18 times in Vesperia.

1. `id` (int): character or object (gadget) by its number; often 6501, 6504, 6502, 6503, 6505, 6506

### is_gadget

`is_gadget(id)`

No. 132. Returns `int`: exists. Called 7 times in Vesperia.

1. `id` (int): character or object (gadget) by its number; often 6501

### is_person

`is_person(chara)`

No. 135. Called 11 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### get_distance_v2v

`get_distance_v2v(pos, target_pos)`

No. 137. Called 2 times in Vesperia.

1. `pos` (address of `Vec3`): position (x, y, z)
2. `target_pos` (address of `Vec3`): target pos

### set_camera_from_relative

`set_camera_from_relative(x, y, z, distance)`

No. 141. Called 95 times in Vesperia.

1. `x` (int): position on the x axis; often 70, 90, 85, 100, 80, 95
2. `y` (int): height; often 10, 0, 5, -10, 20, -5
3. `z` (int): position on the z axis; often 0
4. `distance` (int): distance; often 500, 400, 300, 1000, 600, 700

### unregister_conversation

`unregister_conversation(chara)`

No. 143. Called 2 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### btl_request

`btl_request(unit, request, request_param)`

No. 145. Called 1,284 times in Vesperia.

1. `unit` (int): unit in the battle
2. `request` (int): request; one of [REQUEST](#constants-of-request)
3. `request_param` (address of `RequestParam`): request param

### btl_set_param_f

`btl_set_param_f(unit, btl_param, value)`

No. 147. Called 11,942 times in Vesperia.

1. `unit` (int): unit in the battle
2. `btl_param` (int): btl param; one of [BTL_PARAM](#constants-of-btl_param)
3. `value` (float): depends on argument 2

### btl_get_param_f

`btl_get_param_f(unit, btl_param)`

No. 148. Returns `float`: depends on argument 2. Called 9,323 times in Vesperia.

1. `unit` (int): unit in the battle
2. `btl_param` (int): btl param; one of [BTL_PARAM](#constants-of-btl_param)

### btl_check_flag

`btl_check_flag(unit, flag)`

No. 149. Called 293 times in Vesperia.

1. `unit` (int): unit in the battle
2. `flag` (int): flag; often 300, 600, 200, 550, 32, 520

### btl_get_magic_arts_param

`btl_get_magic_arts_param(arts, param)`

No. 158. Called 549 times in Vesperia.

1. `arts` (int): arts; often 1384, 1408, 1630, 167, 169, 170
2. `param` (int): number of the setting; often 16, 2, 5

### btl_get_enable_use_magic_arts_list_num

`btl_get_enable_use_magic_arts_list_num(unit)`

No. 160. Returns `u32`. Called 12 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_get_enable_use_magic_arts_list

`btl_get_enable_use_magic_arts_list(unit, index)`

No. 161. Returns `u32`. Called 12 times in Vesperia.

1. `unit` (int): unit in the battle
2. `index` (int): index

### btl_check_use_magic_arts

`btl_check_use_magic_arts(unit, arts)`

No. 162. Called 1,140 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 1667, 668, 1121, 1668, 1047, 812

### btl_check_chain_magic_arts

`btl_check_chain_magic_arts(unit, arts)`

No. 163. Called 12 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 1047, 812, 1308, 1324, 1326, 651

### sqrtf

`sqrtf(value)`

No. 165. Returns `float`: root. Called 26 times in Vesperia.

1. `value` (float): new value

### fabs

`fabs(value)`

No. 167. Returns `float`: absolute instead of relative. Called 209 times in Vesperia.

1. `value` (float): new value

### set_camera_motion_file

`set_camera_motion_file(motion_file, motion_define)`

No. 168. Called once in Vesperia.

1. `motion_file` (address): motion file
2. `motion_define` (address): motion define

### set_camera_motion

`set_camera_motion(motion_name)`

No. 169. Called 41 times in Vesperia.

1. `motion_name` (int): name of the motion; often 0

### btl_start_degenerate_bg

`btl_start_degenerate_bg(unit, frames, life, red, green, blue)`

No. 170. Called 90 times in Vesperia.

1. `unit` (int): unit in the battle
2. `frames` (int): duration in frames; often 0
3. `life` (int): life; often 0, 160, 200
4. `red` (float): red
5. `green` (float): green
6. `blue` (float): blue

### set_kk

`set_kk(id, parent_chara, bone, model_name)`

No. 175. Called 2 times in Vesperia.

1. `id` (int): character or object (gadget) by its number; often 8500, 8501
2. `parent_chara` (int): parent chara; one of [CHARA](#constants-of-chara)
3. `bone` (int): bone of the model; one of [BONE](#constants-of-bone)
4. `model_name` (text): name of the model

### set_map_layer_param

`set_map_layer_param(layer_name, layer_param, value)`

No. 185. Called 26 times in Vesperia.

1. `layer_name` (text): layer name
2. `layer_param` (int): layer param; one of [LAYER_PARAM](#constants-of-layer_param)
3. `value` (float): depends on argument 2

### get_map_layer_param

`get_map_layer_param(layer_name, layer_param)`

No. 186. Returns `float`: depends on argument 2. Called 19 times in Vesperia.

1. `layer_name` (address): layer name
2. `layer_param` (int): layer param; one of [LAYER_PARAM](#constants-of-layer_param)

### mtx_rotation_x

`mtx_rotation_x(mtx, angle)`

No. 188. Called 15 times in Vesperia.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `angle` (float): angle

### mtx_rotation_y

`mtx_rotation_y(mtx, angle)`

No. 189. Called 270 times in Vesperia.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `angle` (float): angle

### mtx_rotation_z

`mtx_rotation_z(mtx, angle)`

No. 190. Called 12 times in Vesperia.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `angle` (float): angle

### mtx_scaling

`mtx_scaling(mtx, x, y, z)`

No. 191. Called 2 times in Vesperia.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `x` (float): position on the x axis
3. `y` (float): height
4. `z` (float): position on the z axis

### mtx_translation

`mtx_translation(mtx, x, y, z)`

No. 192. Called 45 times in Vesperia.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `x` (float): position on the x axis
3. `y` (float): height
4. `z` (float): position on the z axis

### mtx_multiply

`mtx_multiply(mtx, mtx1, mtx2)`

No. 193. Called 37 times in Vesperia.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `mtx1` (address of `Matrix`): mtx1
3. `mtx2` (address of `Matrix`): mtx2

### mtx_identity

`mtx_identity(mtx)`

No. 194. Called 38 times in Vesperia.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function

### vec_add

`vec_add(vec, vec1, vec2)`

No. 195. Called 21 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `vec1` (address of `Vec3`): vec1
3. `vec2` (address of `Vec3`): vec2

### vec_cross

`vec_cross(vec, vec1, vec2)`

No. 196. Called 78 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `vec1` (address of `Vec3`): vec1
3. `vec2` (address of `Vec3`): vec2

### vec_dot

`vec_dot(vec1, vec2)`

No. 197. Returns `float`: dot. Called 13 times in Vesperia.

1. `vec1` (address of `Vec3`): vec1
2. `vec2` (address of `Vec3`): vec2

### vec_length

`vec_length(vec)`

No. 198. Returns `float`: length. Called 393 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z)

### vec_transform_v3

`vec_transform_v3(vec, source, mtx)`

No. 199. Called 300 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `source` (address of `Vec3`): address that is copied from
3. `mtx` (address of `Matrix`): 4x4 matrix

### memset

`memset(buffer, value, size)`

No. 200. Called 208 times in Vesperia.

1. `buffer` (address): address of memory, filled in by the function
2. `value` (int): new value; often 0
3. `size` (int): size in bytes; often 752, 256, 44, 128, 12, 28

### memcpy

`memcpy(buffer, source, size)`

No. 201. Called 32 times in Vesperia.

1. `buffer` (address): address of memory, filled in by the function
2. `source` (address): address that is copied from
3. `size` (int): size in bytes; often 32, 12

### get_motion_define_param

`get_motion_define_param(motion_define, motion_name, param, value)`

No. 202. Called 4 times in Vesperia.

1. `motion_define` (address): motion define
2. `motion_name` (address): name of the motion
3. `param` (int): number of the setting; often 10, 17, 4, 9
4. `value` (int): new value

### item_getcount

`item_getcount(item)`

No. 205. Called 6 times in Vesperia.

1. `item` (int): item; often 1540, 1541, 1913

### set_motion_ex

`set_motion_ex(chara, motion_name, flags, time)`

No. 206. Called 25 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `motion_name` (text): name of the motion
3. `flags` (int): flags; often 1
4. `time` (float): time

### unregister_ai

`unregister_ai(chara)`

No. 209. Called once in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### party_in

`party_in(chara)`

No. 213. Called 2 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### crossfade

`crossfade(frames)`

No. 215. Called 127 times in Vesperia.

1. `frames` (float): duration in frames

### get_last_error

`get_last_error()`

No. 218. Called 7 times in Vesperia.

### register_footmark

`register_footmark(chara)`

No. 228. Called 5 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### unregister_footmark

`unregister_footmark(chara)`

No. 229. Called once in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### set_effect_scene_time

`set_effect_scene_time(effect, scene_time)`

No. 230. Called 263 times in Vesperia.

1. `effect` (address): effect handle
2. `scene_time` (float): scene time

### strcpy

`strcpy(text, source)`

No. 232. Called 749 times in Vesperia.

1. `text` (address): text, filled in by the function
2. `source` (text): address that is copied from

### strcmp

`strcmp(text, text2)`

No. 233. Called 16 times in Vesperia.

1. `text` (text): text
2. `text2` (text): text2

### strlen

`strlen(text)`

No. 234. Returns `int`: length. Called 6 times in Vesperia.

1. `text` (text): text

### strcat

`strcat(text, source)`

No. 235. Called 6 times in Vesperia.

1. `text` (address): text, filled in by the function
2. `source` (text): address that is copied from

### music

`music(music_name, volume, msec, fadein)`

No. 236. Called 7 times in Vesperia.

1. `music_name` (text): name of the music
2. `volume` (float): volume
3. `msec` (int): duration in milliseconds; often 1000
4. `fadein` (int): fadein; often 1

### get_camera_data

`get_camera_data(camera_data)`

No. 247. Called 39 times in Vesperia.

1. `camera_data` (address of `CameraData`): camera data

### force_update_dynamic_bone

`force_update_dynamic_bone(chara)`

No. 248. Called once in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### set_effect_scene_motion

`set_effect_scene_motion(effect, motion_name)`

No. 256. Called 33 times in Vesperia.

1. `effect` (address): effect handle
2. `motion_name` (text): name of the motion

### scenario_window

`scenario_window(window, place, type, flags, message)`

No. 257. Called 31 times in Vesperia.

1. `window` (int): window
2. `place` (int): place
3. `type` (int): type
4. `flags` (int): flags
5. `message` (address of `ScenarioMessage`): text or number of the message

### set_effect_param_by_btl_ef_file

`set_effect_param_by_btl_ef_file(effect, effect_file)`

No. 278. Called 946 times in Vesperia.

1. `effect` (address): effect handle
2. `effect_file` (int): effect file; often 720, 1074, 1205, 1208, 35, 1077

### get_speed_rate_by_btl_ef_file

`get_speed_rate_by_btl_ef_file(effect_file)`

No. 279. Returns `float`: speed rate. Called 813 times in Vesperia.

1. `effect_file` (int): effect file; often 1205, 105, 106, 107, 1091, 111

### btl_init_effect_param

`btl_init_effect_param(effect)`

No. 290. Called 1,458 times in Vesperia.

1. `effect` (address): effect handle

### set_mapdef

`set_mapdef(map_effect, mapdef_name)`

No. 291. Called 567 times in Vesperia.

1. `map_effect` (int): map effect; one of [MAP_EFFECT](#constants-of-map_effect)
2. `mapdef_name` (int): mapdef name; often 0

### set_mapdef_shifttime

`set_mapdef_shifttime(map_effect, seconds)`

No. 292. Called 371 times in Vesperia.

1. `map_effect` (int): map effect; one of [MAP_EFFECT](#constants-of-map_effect)
2. `seconds` (float): duration in seconds

### btl_set_param

`btl_set_param(unit, btl_param, value)`

No. 293. Called 35,412 times in Vesperia.

1. `unit` (int): unit in the battle
2. `btl_param` (int): btl param; one of [BTL_PARAM](#constants-of-btl_param)
3. `value` (int): depends on argument 2; often 0, 1, 488, 300, 100, 50

### btl_get_param

`btl_get_param(unit, btl_param)`

No. 294. Returns `int`: depends on argument 2. Called 35,769 times in Vesperia.

1. `unit` (int): unit in the battle
2. `btl_param` (int): btl param; one of [BTL_PARAM](#constants-of-btl_param)

### move_pos_ex

`move_pos_ex(chara, x, y, z, frames, speed)`

No. 302. Called 7 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `x` (int): position on the x axis; often 0
3. `y` (int): height; often 0
4. `z` (int): position on the z axis; often 0
5. `frames` (int): duration in frames; often 550, 500, 2000
6. `speed` (float): speed

### quake

`quake(power, power2, interval, time)`

No. 304. Called 2 times in Vesperia.

1. `power` (float): strength
2. `power2` (float): power2
3. `interval` (float): interval
4. `time` (float): time

### stricmp

`stricmp(text, text2)`

No. 314. Called 2 times in Vesperia.

1. `text` (text): text
2. `text2` (text): text2

### strnicmp

`strnicmp(text, text2, length)`

No. 315. Called 3 times in Vesperia.

1. `text` (text): text
2. `text2` (int): text2
3. `length` (int): length; often 5

### btl_check_auto_magic_arts

`btl_check_auto_magic_arts(unit, arts)`

No. 320. Called 1,130 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 1667, 668, 1121, 1668

### btl_start_system_fix

`btl_start_system_fix(unit)`

No. 323. Called 349 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_end_system_fix

`btl_end_system_fix(unit)`

No. 324. Called 1,417 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_get_magic_arts_use_count

`btl_get_magic_arts_use_count(unit, arts)`

No. 325. Returns `u32`: use count. Called 331 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 1405, 1430, 1431, 1600, 252, 301

### btl_set_magic_arts_use_count

`btl_set_magic_arts_use_count(unit, arts, use_count)`

No. 326. Called 39 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 1710, 1342, 1600, 1634, 1635, 1636
3. `use_count` (int): use count

### btl_disp_magic_arts_name

`btl_disp_magic_arts_name(unit, arts)`

No. 331. Called 740 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 1414, 1415, 44, 910, 168, 228

### btl_disp_magic_arts_string

`btl_disp_magic_arts_string(unit, string_id)`

No. 332. Called 244 times in Vesperia.

1. `unit` (int): unit in the battle
2. `string_id` (int): string id; often 0x2bf3b, 0x2bf24, 180000, 0x2bf2c, 0x2bf2d, 0x2bf38

### set_instance_person

`set_instance_person(chara, source_chara, x, y, z)`

No. 333. Called once in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `source_chara` (int): source chara; one of [CHARA](#constants-of-chara)
3. `x` (int): position on the x axis
4. `y` (int): height
5. `z` (int): position on the z axis

### get_effect_scene_time

`get_effect_scene_time(effect)`

No. 334. Returns `float`: scene time. Called 174 times in Vesperia.

1. `effect` (address): effect handle

### btl_end_degenerate_bg

`btl_end_degenerate_bg(unit)`

No. 335. Called 205 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_start_fix_camera

`btl_start_fix_camera(unit, arg2)`

No. 344. Called 108 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arg2` (int): unknown

### btl_end_fix_camera

`btl_end_fix_camera(unit, arg2)`

No. 345. Called 1,409 times in Vesperia.

1. `unit` (int): unit in the battle
2. `arg2` (int): unknown

### btl_set_fix_target

`btl_set_fix_target(unit, target_type, flags, target, bone)`

No. 346. Called 138 times in Vesperia.

1. `unit` (int): unit in the battle
2. `target_type` (int): target type; often 1, 0, 2
3. `flags` (int): flags
4. `target` (int): target; often 0
5. `bone` (int): bone of the model; one of [BONE](#constants-of-bone)

### btl_set_fix_param

`btl_set_fix_param(unit, kind, arg3, arg4, arg5, arg6, angle, arg8, length)`

No. 347. Called 442 times in Vesperia.

1. `unit` (int): unit in the battle
2. `kind` (int): kind; often 0, 1, 3, 2, 4, 5
3. `arg3` (int): unknown
4. `arg4` (int): unknown
5. `arg5` (int): unknown
6. `arg6` (float): unknown
7. `angle` (float): angle
8. `arg8` (float): unknown
9. `length` (float): length

### btl_set_fix_pos

`btl_set_fix_pos(unit, enable)`

No. 348. Called 41 times in Vesperia.

1. `unit` (int): unit in the battle
2. `enable` (int): 1 on, 0 off

### btl_set_fix_rot_y

`btl_set_fix_rot_y(unit, enable)`

No. 349. Called 13 times in Vesperia.

1. `unit` (int): unit in the battle
2. `enable` (int): 1 on, 0 off

### btl_set_fix_lock_camera

`btl_set_fix_lock_camera(unit, enable)`

No. 350. Called 9 times in Vesperia.

1. `unit` (int): unit in the battle
2. `enable` (int): 1 on, 0 off

### btl_check_fix_reverse

`btl_check_fix_reverse(unit)`

No. 351. Called 10 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_init_camera_position

`btl_init_camera_position()`

No. 352. Called 23 times in Vesperia.

### btl_set_all_effect_pause

`btl_set_all_effect_pause(pause)`

No. 355. Called 1,836 times in Vesperia.

1. `pause` (int): 1 paused, 0 running; often 0, 1

### btl_destroy_all_effect

`btl_destroy_all_effect(arg1, arg2)`

No. 357. Called 44 times in Vesperia.

1. `arg1` (int): unknown; often 1
2. `arg2` (int): unknown; often 1, 0

### atan2f

`atan2f(x, z)`

No. 360. Returns `float`: angle. Called 13 times in Vesperia.

1. `x` (float): position on the x axis
2. `z` (float): position on the z axis

### set_color_by_btl_color_pattern

`set_color_by_btl_color_pattern(gadget_arg, pattern, index)`

No. 361. Called 8 times in Vesperia.

1. `gadget_arg` (address of `GadgetArg`): gadget arg
2. `pattern` (int): pattern; often 1220, 128, 129, 130, 131, 177
3. `index` (int): index

### btl_before_effect_degenerate

`btl_before_effect_degenerate(effect)`

No. 362. Called 1,604 times in Vesperia.

1. `effect` (address): effect handle

### btl_set_effect_param

`btl_set_effect_param(effect, effect_param, value)`

No. 364. Called 23,371 times in Vesperia.

1. `effect` (address): effect handle
2. `effect_param` (int): effect param; one of [EFFECT_PARAM](#constants-of-effect_param)
3. `value` (int): depends on argument 2; often 1, 8, 0, 3, 4, 2

### btl_set_effect_param_f

`btl_set_effect_param_f(effect, effect_param, value)`

No. 365. Called 1,041 times in Vesperia.

1. `effect` (address): effect handle
2. `effect_param` (int): effect param; one of [EFFECT_PARAM](#constants-of-effect_param)
3. `value` (float): depends on argument 2

### btl_get_effect_base_dir

`btl_get_effect_base_dir()`

No. 366. Called 7 times in Vesperia.

### btl_set_effect_link

`btl_set_effect_link(effect, link_effect)`

No. 370. Called 116 times in Vesperia.

1. `effect` (address): effect handle
2. `link_effect` (address): link effect

### move_pos_spline

`move_pos_spline(chara, points, point_count, frames, speed)`

No. 372. Called once in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `points` (address of `Vec3`): list of positions
3. `point_count` (int): number of positions; often 3
4. `frames` (int): duration in frames; often 500
5. `speed` (float): speed

### ef_set_btl_effect_param

`ef_set_btl_effect_param(arg1, param, value)`

No. 373. Called 118 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `param` (int): number of the setting (guess)
3. `value` (int): new value (guess)

### ef_set_btl_effect_param_f

`ef_set_btl_effect_param_f(arg1, arg2, arg3)`

No. 374. Called 9 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown
3. `arg3` (float): unknown

### btl_cross_fade

`btl_cross_fade(frames)`

No. 375. Called 20 times in Vesperia.

1. `frames` (int): duration in frames; often 15, 6, 30, 10

### get_effect_bone_matrix

`get_effect_bone_matrix(mtx, effect, arg3)`

No. 376. Called 8 times in Vesperia.

1. `mtx` (address): address of a 4x4 matrix (guess)
2. `effect` (address): effect handle (guess)
3. `arg3` (int): unknown; often 5441, 4269, 6985

### vec_normalize

`vec_normalize(vec, source)`

No. 377. Returns `int`: length. Called 250 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `source` (address of `Vec3`): address that is copied from

### vec_calc_angle

`vec_calc_angle(vec1, vec2)`

No. 378. Returns `float`: angle. Called 170 times in Vesperia.

1. `vec1` (address of `Vec3`): vec1
2. `vec2` (address of `Vec3`): vec2

### world_to_screen

`world_to_screen(screen_pos, pos)`

No. 379. Called once in Vesperia.

1. `screen_pos` (address of `Vec3`): position on the screen (x, y)
2. `pos` (address of `Vec3`): position (x, y, z)

### add_gald

`add_gald(gald)`

No. 382. Called once in Vesperia.

1. `gald` (int): money

### get_gald

`get_gald()`

No. 383. Returns `int`: money. Called once in Vesperia.

### is_party

`is_party(chara)`

No. 395. Called 9 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### snd_init_finish

`snd_init_finish()`

No. 401. Called 10 times in Vesperia.

### snd_event_start

`snd_event_start(msec)`

No. 402. Called 10 times in Vesperia.

1. `msec` (int): duration in milliseconds; often 500

### se_lp_2d

`se_lp_2d(track_no, se_name, volume, pan, duck)`

No. 404. Called 8 times in Vesperia.

1. `track_no` (int): track of the sound; often 0xf4241, 1000000, 0xf4268
2. `se_name` (text): name of the sound effect
3. `volume` (float): volume
4. `pan` (float): balance between left and right
5. `duck` (int): duck; often 0

### se_stop

`se_stop(track_no, msec)`

No. 408. Called 8 times in Vesperia.

1. `track_no` (int): track of the sound; often 0xf4241, 1000000, 0xf4268
2. `msec` (int): duration in milliseconds; often 0, 2000, 3000, 5000

### set_effect_param_by_effect_parts_param

`set_effect_param_by_effect_parts_param(arg1, arg2)`

No. 421. Called once in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown

### btl_is_generate_effect

`btl_is_generate_effect(effect)`

No. 426. Called 4 times in Vesperia.

1. `effect` (address): effect handle

### ef_destroy_link_effect

`ef_destroy_link_effect(arg1, arg2)`

No. 429. Called 13 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown

### se_os_2d

`se_os_2d(se_name, volume, pan, duck)`

No. 434. Called 45 times in Vesperia.

1. `se_name` (text): name of the sound effect
2. `volume` (float): volume
3. `pan` (float): balance between left and right
4. `duck` (int): duck; often 0

### btl_add_effect_generate_command

`btl_add_effect_generate_command(effect_group, command)`

No. 443. Called 7,472 times in Vesperia.

1. `effect_group` (address): effect group handle
2. `command` (address): address of the command structure

### btl_add_effect_group_command

`btl_add_effect_group_command(effect_group, command)`

No. 445. Called 185 times in Vesperia.

1. `effect_group` (address): effect group handle
2. `command` (address of `EffectGroupCommand`): address of the command structure

### btl_boot_effect_group

`btl_boot_effect_group(effect_group)`

No. 446. Called 1,504 times in Vesperia.

1. `effect_group` (address): effect group handle

### btl_add_effect_group_boot_command

`btl_add_effect_group_boot_command(effect_group, command)`

No. 450. Called 83 times in Vesperia.

1. `effect_group` (address): effect group handle
2. `command` (address): address of the command structure

### btl_regist_effect_group_effect

`btl_regist_effect_group_effect(effect_group, effect)`

No. 451. Called 115 times in Vesperia.

1. `effect_group` (address): effect group handle
2. `effect` (address): effect handle

### repeat_value

`repeat_value(value, min, max)`

No. 459. Called 13 times in Vesperia.

1. `value` (type unknown): new value
2. `min` (float): lowest value
3. `max` (float): highest value

### btl_set_effect_generate_command

`btl_set_effect_generate_command(command, command_type, value)`

No. 464. Called 40 times in Vesperia.

1. `command` (address): address of the command structure
2. `command_type` (int): command type; often 2, 1, 3, 4, 0
3. `value` (address): new value

### ef_play_se

`ef_play_se(arg1, se_name)`

No. 465. Called 947 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `se_name` (int): name of the sound effect (guess)

### ef_stop_se

`ef_stop_se(arg1, arg2, arg3)`

No. 466. Called 3 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### ef_is_play_se

`ef_is_play_se(arg1, arg2)`

No. 467. Called 875 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown

### clamp_value

`clamp_value(value, min, max)`

No. 471. Returns `float`. Called 4 times in Vesperia.

1. `value` (type unknown): new value
2. `min` (float): lowest value
3. `max` (float): highest value

### cancel_move_pos

`cancel_move_pos(chara)`

No. 472. Called once in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### get_window_free_id

`get_window_free_id()`

No. 487. Called once in Vesperia.

### vec_scale

`vec_scale(vec, source, scale)`

No. 490. Called 47 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `source` (address of `Vec3`): address that is copied from
3. `scale` (float): address of a size (x, y, z)

### vec_subtract

`vec_subtract(vec, vec1, vec2)`

No. 491. Called 52 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `vec1` (address of `Vec3`): vec1
3. `vec2` (address of `Vec3`): vec2

### register_stencil_order_chara_camera

`register_stencil_order_chara_camera(arg1, arg2, arg3, arg4)`

No. 492. Called once in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 0
3. `arg3` (address): unknown
4. `arg4` (float): unknown

### register_stencil_order_effect_camera

`register_stencil_order_effect_camera(effect, arg2, arg3, arg4, arg5)`

No. 495. Called 851 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 0
4. `arg4` (float): unknown
5. `arg5` (int): unknown

### register_stencil_order_effect_group

`register_stencil_order_effect_group(effect, arg2, arg3)`

No. 497. Called 10 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### btl_get_effect_param

`btl_get_effect_param(effect, arg2)`

No. 499. Called 8 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (int): unknown; often 71, 0, 1

### btl_get_effect_param_f

`btl_get_effect_param_f(effect, effect_param)`

No. 500. Returns `float`: depends on argument 2. Called 47 times in Vesperia.

1. `effect` (address): effect handle
2. `effect_param` (int): effect param; one of [EFFECT_PARAM](#constants-of-effect_param)

### ef_get_btl_effect_param

`ef_get_btl_effect_param(arg1, param)`

No. 501. Called 101 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `param` (int): number of the setting (guess); often 31

### ef_get_btl_effect_param_f

`ef_get_btl_effect_param_f(arg1, arg2)`

No. 502. Called once in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown

### mtx_transpose

`mtx_transpose(arg1, id)`

No. 506. Called once in Vesperia.

1. `arg1` (address): unknown
2. `id` (address): character or object (gadget) by its number

### btl_get_pad_button_on

`btl_get_pad_button_on(unit, button)`

No. 508. Called 375 times in Vesperia.

1. `unit` (int): unit in the battle
2. `button` (int): button; often 1, 2, 3, 0, 4, 6

### btl_get_pad_button_press

`btl_get_pad_button_press(unit, button)`

No. 510. Called 65 times in Vesperia.

1. `unit` (int): unit in the battle
2. `button` (int): button; often 6, 4, 5, 0, 1, 2

### info_window_ex

`info_window_ex(window, flags, title, text, ...)`

No. 513. Called 62 times in Vesperia.

1. `window` (int): window
2. `flags` (int): flags
3. `title` (type unknown): title above the text
4. `text` (text): text
5. further arguments: the values for the placeholders in the text

### get_lang

`get_lang()`

No. 514. Returns `int`: language. Called 101 times in Vesperia.

### vec_lerp

`vec_lerp(vec, vec1, vec2, rate)`

No. 516. Called once in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z)
2. `vec1` (address of `Vec3`): vec1
3. `vec2` (address of `Vec3`): vec2
4. `rate` (float): factor

### set_window_param

`set_window_param(window, window_param, value)`

No. 519. Called 2 times in Vesperia.

1. `window` (int): window; often 0
2. `window_param` (int): window param; one of [WINDOW_PARAM](#constants-of-window_param)
3. `value` (int): depends on argument 2; often 1, 3

### btl_ground_break

`btl_ground_break(unit, x, z, radius, count)`

No. 520. Called 26 times in Vesperia.

1. `unit` (int): unit in the battle
2. `x` (float): position on the x axis
3. `z` (float): position on the z axis
4. `radius` (float): radius
5. `count` (int): number of entries; often 5, 2, 8, 4, 0, 1

### btl_get_pad_button_on_invalid_demo

`btl_get_pad_button_on_invalid_demo(arg1, arg2)`

No. 521. Called once in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 4

### btl_set_bone_hide

`btl_set_bone_hide(unit, bone, hide)`

No. 524. Called 6 times in Vesperia.

1. `unit` (int): unit in the battle
2. `bone` (int): bone of the model; one of [BONE](#constants-of-bone)
3. `hide` (int): 1 hidden, 0 shown; often 1

### set_ground_clip_stencil_order_effect

`set_ground_clip_stencil_order_effect(effect, arg2)`

No. 525. Called 42 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (int): unknown

### btl_start_mystic_bg

`btl_start_mystic_bg()`

No. 532. Called 36 times in Vesperia.

### btl_end_mystic_bg

`btl_end_mystic_bg(white)`

No. 533. Called 74 times in Vesperia.

1. `white` (int): white; often 0, 1

### btl_add_effect_attack_status_set

`btl_add_effect_attack_status_set(effect, frame, attack_status)`

No. 534. Called 345 times in Vesperia.

1. `effect` (address): effect handle
2. `frame` (int): frame; often 0, 60, 30, 90, 1, 2
3. `attack_status` (int): number of the attack's data; one of [STATUS](#constants-of-status)

### btl_is_ground_break

`btl_is_ground_break()`

No. 538. Called once in Vesperia.

### btl_get_ground_break_scene_name

`btl_get_ground_break_scene_name(arg1)`

No. 539. Called once in Vesperia.

1. `arg1` (int): unknown

### btl_is_use_skill

`btl_is_use_skill(unit, skill)`

No. 542. Called 2,432 times in Vesperia.

1. `unit` (int): unit in the battle
2. `skill` (int): skill; often 223, 58, 31, 54, 68, 69

### btl_init_chain_history

`btl_init_chain_history(unit)`

No. 543. Called 2 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_set_work

`btl_set_work(unit, work, value)`

No. 544. Called 828 times in Vesperia.

1. `unit` (int): unit in the battle
2. `work` (int): work; often 11, 12, 10, 70, 71, 105
3. `value` (int): new value; often 0, 1, 2, -1, 3, 6

### btl_get_work

`btl_get_work(unit, work)`

No. 545. Called 506 times in Vesperia.

1. `unit` (int): unit in the battle
2. `work` (int): work; often 11, 12, 101, 70, 71, 318

### btl_set_work_f

`btl_set_work_f(unit, work, value)`

No. 546. Called 66 times in Vesperia.

1. `unit` (int): unit in the battle
2. `work` (int): work; often 100, 104, 81, 247, 248, 249
3. `value` (float): new value

### btl_get_work_f

`btl_get_work_f(unit, work)`

No. 547. Returns `float`. Called 102 times in Vesperia.

1. `unit` (int): unit in the battle
2. `work` (int): work; often 100, 248, 317, 81, 247, 249

### set_rotate_bone_direct

`set_rotate_bone_direct(chara, bone, x, y, z, time)`

No. 549. Called 24 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `bone` (int): bone of the model; one of [BONE](#constants-of-bone)
3. `x` (float): position on the x axis
4. `y` (float): height
5. `z` (float): position on the z axis
6. `time` (float): time

### clear_rotate_bone

`clear_rotate_bone(chara, time)`

No. 550. Called 4 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `time` (float): time

### btl_set_effect_at_blow_chara

`btl_set_effect_at_blow_chara(unit, target_unit)`

No. 551. Called once in Vesperia.

1. `unit` (int): unit in the battle
2. `target_unit` (type unknown): unit in the battle that is the target

### btl_exec_fb

`btl_exec_fb(unit)`

No. 552. Called 27 times in Vesperia.

1. `unit` (int): unit in the battle

### get_effect_2dp_string_param

`get_effect_2dp_string_param(effect)`

No. 553. Returns `void *`. Called 11 times in Vesperia.

1. `effect` (address): effect handle (guess)

### get_effect_2dp_string_length

`get_effect_2dp_string_length(effect, arg2, arg3)`

No. 554. Called 12 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### btl_get_bg_radius

`btl_get_bg_radius()`

No. 555. Returns `float`. Called 289 times in Vesperia.

### get_num_of_party

`get_num_of_party()`

No. 557. Returns `u32`. Called 6 times in Vesperia.

### set_order

`set_order(index, chara)`

No. 558. Called 4 times in Vesperia.

1. `index` (int): index; often 0
2. `chara` (int): chara; one of [CHARA](#constants-of-chara)

### get_order

`get_order(index)`

No. 559. Called 9 times in Vesperia.

1. `index` (int): index

### btl_get_battle_state

`btl_get_battle_state()`

No. 564. Returns `u32`: battle state. Called 262 times in Vesperia.

### set_weather_ex

`set_weather_ex(weather, time)`

No. 566. Called once in Vesperia.

1. `weather` (text): weather
2. `time` (float): time

### set_screen_blur_enable

`set_screen_blur_enable(enable)`

No. 569. Called 95 times in Vesperia.

1. `enable` (int): 1 on, 0 off; often 1, 0

### end_screen_blur

`end_screen_blur(frames)`

No. 570. Called 41 times in Vesperia.

1. `frames` (int): duration in frames; often 16, 10

### set_screen_blur_level

`set_screen_blur_level(frames, blur_level)`

No. 571. Called 105 times in Vesperia.

1. `frames` (int): duration in frames; often 0, 16, 20, 8, 30, 60
2. `blur_level` (float): blur level

### set_screen_blur_scale

`set_screen_blur_scale(frames, blur_scale_x, blur_scale_y)`

No. 572. Called 97 times in Vesperia.

1. `frames` (int): duration in frames; often 0, 16, 4, 20, 30, 10
2. `blur_scale_x` (float): blur scale x
3. `blur_scale_y` (float): blur scale y

### set_screen_blur_move

`set_screen_blur_move(frames, x, y)`

No. 574. Called 5 times in Vesperia.

1. `frames` (int): duration in frames; often 8, 0, 32, 4
2. `x` (float): position on the x axis
3. `y` (float): height

### get_camera_pos

`get_camera_pos(from, at, up)`

No. 577. Called once in Vesperia.

1. `from` (address of `Vec3`): camera position
2. `at` (address of `Vec3`): address of the point the camera looks at
3. `up` (address of `Vec3`): up; often 0

### btl_start_event

`btl_start_event()`

No. 578. Called 43 times in Vesperia.

### btl_end_event

`btl_end_event()`

No. 579. Called 86 times in Vesperia.

### btl_create_chara_request

`btl_create_chara_request(create_request)`

No. 580. Returns `int`: unit in the battle. Called 24 times in Vesperia.

1. `create_request` (address of `CreateRequest`): create request

### btl_get_battle_time

`btl_get_battle_time()`

No. 581. Called 6 times in Vesperia.

### btl_exec_rover_item

`btl_exec_rover_item(unit)`

No. 582. Called 2 times in Vesperia.

1. `unit` (int): unit in the battle

### set_footsteps_se_vol

`set_footsteps_se_vol(volume)`

No. 596. Called 3 times in Vesperia.

1. `volume` (float): volume

### btl_set_camera_air_mode

`btl_set_camera_air_mode(unit, enable)`

No. 603. Called 3 times in Vesperia.

1. `unit` (int): unit in the battle
2. `enable` (int): 1 on, 0 off; often 0, 1

### replace_chara_texture

`replace_chara_texture(chara, texture_name, new_texture_name)`

No. 604. Called 20 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `texture_name` (text): texture name
3. `new_texture_name` (text): new texture name

### btl_set_cursor_draw

`btl_set_cursor_draw(enable)`

No. 605. Called 220 times in Vesperia.

1. `enable` (int): 1 on, 0 off; often 1, 0

### btl_check_generate_enemy

`btl_check_generate_enemy(index)`

No. 610. Called 5 times in Vesperia.

1. `index` (type unknown): index

### btl_delete_chara_request

`btl_delete_chara_request(unit)`

No. 611. Called 14 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_set_base_elem_def

`btl_set_base_elem_def(unit, element, value)`

No. 612. Called once in Vesperia.

1. `unit` (int): unit in the battle
2. `element` (int): element
3. `value` (int): new value

### btl_get_base_elem_def

`btl_get_base_elem_def(unit, element)`

No. 613. Called once in Vesperia.

1. `unit` (int): unit in the battle
2. `element` (int): element

### btl_get_tactics

`btl_get_tactics(unit, tactics)`

No. 614. Returns `u32`. Called 4,031 times in Vesperia.

1. `unit` (int): unit in the battle
2. `tactics` (int): tactics; one of [TACTICS](#constants-of-tactics)

### get_btl_rank

`get_btl_rank()`

No. 615. Returns `int`: rank. Called 295 times in Vesperia.

### btl_search_area

`btl_search_area(pos, unit, target_group)`

No. 616. Returns `int`: found unit. Called 1,677 times in Vesperia.

1. `pos` (address of `Vec3`): position (x, y, z)
2. `unit` (int): unit in the battle
3. `target_group` (int): which side is searched; often 1, 0, 2

### btl_get_priority_player_no

`btl_get_priority_player_no()`

No. 617. Called 282 times in Vesperia.

### btl_get_over_limits_point

`btl_get_over_limits_point(unit)`

No. 618. Returns `float`. Called 8 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_get_over_limits_point_rate

`btl_get_over_limits_point_rate(unit)`

No. 619. Returns `float`. Called 148 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_get_over_limits_max_level

`btl_get_over_limits_max_level(unit)`

No. 620. Called 141 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_check_status_tc

`btl_check_status_tc(unit, status)`

No. 621. Called 4,260 times in Vesperia.

1. `unit` (int): unit in the battle
2. `status` (int): number of the status value; one of [STATUS](#constants-of-status)

### btl_shutdown

`btl_shutdown(result, arg2)`

No. 622. Called 7 times in Vesperia.

1. `result` (int): result; often 0, 3, 2
2. `arg2` (int): unknown; often 0, 1

### btl_create_effect_group

`btl_create_effect_group(effect_group, unit, effect_count, command_count)`

No. 623. Called 113 times in Vesperia.

1. `effect_group` (address): effect group handle
2. `unit` (int): unit in the battle
3. `effect_count` (int): effect count
4. `command_count` (int): command count

### btl_set_battle_mode

`btl_set_battle_mode(mode)`

No. 624. Called 22 times in Vesperia.

1. `mode` (int): mode

### btl_get_battle_mode

`btl_get_battle_mode()`

No. 625. Returns `u32`. Called 21 times in Vesperia.

### get_bone_pos

`get_bone_pos(pos, unit, bone)`

No. 626. Called 26 times in Vesperia.

1. `pos` (address of `Vec3`): position (x, y, z)
2. `unit` (int): unit in the battle
3. `bone` (int): bone of the model; one of [BONE](#constants-of-bone)

### btl_set_effect_group_param

`btl_set_effect_group_param(effect_group, effect_group_param, value)`

No. 631. Called 113 times in Vesperia.

1. `effect_group` (address): effect group handle
2. `effect_group_param` (int): effect group param; one of [EFFECT_GROUP_PARAM](#constants-of-effect_group_param)
3. `value` (int): depends on argument 2; often 1

### load_sebank

`load_sebank(se_bank, slot)`

No. 638. Called once in Vesperia.

1. `se_bank` (text): se bank
2. `slot` (int): slot; often 0

### btl_register_stencil_order_ref_chara

`btl_register_stencil_order_ref_chara(arg1, arg2, arg3)`

No. 641. Called 2 times in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown; often -1, 0

### set_control_mode

`set_control_mode(index, mode)`

No. 644. Called 11 times in Vesperia.

1. `index` (int): index; often 0
2. `mode` (int): mode; often 1, 0, 2

### get_control_mode

`get_control_mode(index)`

No. 645. Returns `u32`. Called 5 times in Vesperia.

1. `index` (int): index; often 0

### reset_screen_blur_param

`reset_screen_blur_param(frames)`

No. 647. Called 50 times in Vesperia.

1. `frames` (int): duration in frames; often 0

### btl_set_ui_enable

`btl_set_ui_enable(enable, frames)`

No. 651. Called 140 times in Vesperia.

1. `enable` (int): 1 on, 0 off; often 1, 0
2. `frames` (float): duration in frames

### btl_using_effect

`btl_using_effect(arg1)`

No. 653. Called 4 times in Vesperia.

1. `arg1` (int): unknown; often 501, 500

### btl_set_mission_complete

`btl_set_mission_complete(mission, complete)`

No. 660. Called 25 times in Vesperia.

1. `mission` (int): mission; often 4026, 4027, 4028, 4033, 4034, 4035
2. `complete` (int): complete; often 1, 0

### btl_get_mission_complete

`btl_get_mission_complete()`

No. 661. Returns `u32`: mission complete. Called 39 times in Vesperia.

### reset_window

`reset_window(keep)`

No. 672. Called 2 times in Vesperia.

1. `keep` (int): keep; often 0

### btl_display_great

`btl_display_great()`

No. 677. Called 23 times in Vesperia.

### btl_is_display_great

`btl_is_display_great()`

No. 678. Called 23 times in Vesperia.

### get_stream_length

`get_stream_length(stream_name)`

No. 680. Returns `u32`: stream length. Called 332 times in Vesperia.

1. `stream_name` (text): stream name

### ef_end_btl_effect_degenerate

`ef_end_btl_effect_degenerate(arg1)`

No. 681. Called 84 times in Vesperia.

1. `arg1` (type unknown): unknown

### btl_check_not_item_use

`btl_check_not_item_use(unit, check_enemy)`

No. 683. Called 139 times in Vesperia.

1. `unit` (int): unit in the battle
2. `check_enemy` (int): check enemy; often 1

### btl_is_attack_magic

`btl_is_attack_magic()`

No. 684. Called 2 times in Vesperia.

### btl_get_skill_param

`btl_get_skill_param(skill, index)`

No. 687. Called 216 times in Vesperia.

1. `skill` (int): skill; often 58, 366, 427, 325, 410, 416
2. `index` (int): index; often 8

### btl_get_skill_param_f

`btl_get_skill_param_f(skill, index)`

No. 688. Returns `float`. Called 149 times in Vesperia.

1. `skill` (int): skill; often 223
2. `index` (int): index; often 8

### btl_set_mystic_suspend_act

`btl_set_mystic_suspend_act(mystic_suspend)`

No. 689. Called 26 times in Vesperia.

1. `mystic_suspend` (int): mystic suspend; often 0

### btl_get_mystic_suspend_act

`btl_get_mystic_suspend_act()`

No. 690. Returns `int`: mystic suspend. Called 422 times in Vesperia.

### btl_set_camera_pause

`btl_set_camera_pause(pause)`

No. 692. Called 1,479 times in Vesperia.

1. `pause` (int): 1 paused, 0 running; often 0, 1

### btl_cut_change

`btl_cut_change()`

No. 700. Called 5 times in Vesperia.

### btl_set_ctrl_color_bg

`btl_set_ctrl_color_bg(r, g, b)`

No. 705. Called once in Vesperia.

1. `r` (float): r
2. `g` (float): g
3. `b` (float): b

### btl_set_ctrl_color_chara

`btl_set_ctrl_color_chara(r, g, b)`

No. 706. Called once in Vesperia.

1. `r` (float): r
2. `g` (float): g
3. `b` (float): b

### btl_order_effect_event

`btl_order_effect_event(effect, effect_id, unit)`

No. 707. Called 14 times in Vesperia.

1. `effect` (address): effect handle
2. `effect_id` (int): number of the effect
3. `unit` (int): unit in the battle

### btl_quake

`btl_quake(power_x, power_y, interval, frames)`

No. 708. Called 110 times in Vesperia.

1. `power_x` (float): strength
2. `power_y` (float): strength
3. `interval` (float): interval
4. `frames` (int): duration in frames; often 32, 48, 8, 16, 24, 30

### btl_start_act_quake

`btl_start_act_quake(unit)`

No. 709. Called 16 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_end_act_quake

`btl_end_act_quake(unit, frames)`

No. 710. Called 16 times in Vesperia.

1. `unit` (int): unit in the battle
2. `frames` (int): duration in frames

### btl_set_act_quake

`btl_set_act_quake(unit, power_x, power_y, interval, frames)`

No. 711. Called 16 times in Vesperia.

1. `unit` (int): unit in the battle
2. `power_x` (float): strength
3. `power_y` (float): strength
4. `interval` (float): interval
5. `frames` (int): duration in frames

### btl_set_result_process_stop

`btl_set_result_process_stop(stop)`

No. 712. Called 8 times in Vesperia.

1. `stop` (int): stop; often 0, 1

### btl_rewrite_enemy_group

`btl_rewrite_enemy_group(group)`

No. 714. Called 10 times in Vesperia.

1. `group` (int): group; often 1840, 19, 6603, 6604, 6605

### btl_set_enable_limit_time

`btl_set_enable_limit_time(enable)`

No. 715. Called 2 times in Vesperia.

1. `enable` (int): 1 on, 0 off; often 1

### btl_set_limit_time

`btl_set_limit_time(time)`

No. 716. Called 2 times in Vesperia.

1. `time` (type unknown): time

### btl_get_limit_time

`btl_get_limit_time()`

No. 717. Returns `u32`. Called 2 times in Vesperia.

### btl_check_create_chara_cost

`btl_check_create_chara_cost(cost)`

No. 718. Returns `u32`. Called 3 times in Vesperia.

1. `cost` (int): cost

### btl_load_request_chara_pack

`btl_load_request_chara_pack(pack_name)`

No. 719. Called 4 times in Vesperia.

1. `pack_name` (address): pack name

### btl_is_load_chara_pack

`btl_is_load_chara_pack()`

No. 720. Returns `u32`. Called 4 times in Vesperia.

### btl_register_chara_pack

`btl_register_chara_pack(pack_name)`

No. 721. Called 4 times in Vesperia.

1. `pack_name` (address): pack name

### btl_unregister_chara_pack

`btl_unregister_chara_pack(pack_name)`

No. 722. Called 4 times in Vesperia.

1. `pack_name` (address): pack name

### se_lp_vol

`se_lp_vol(track_no, volume, msec)`

No. 725. Called 2 times in Vesperia.

1. `track_no` (int): track of the sound; often 1000000
2. `volume` (float): volume
3. `msec` (int): duration in milliseconds; often 0

### btl_set_bg_layer_speed

`btl_set_bg_layer_speed(layer_name, speed)`

No. 726. Called 11 times in Vesperia.

1. `layer_name` (address): layer name
2. `speed` (float): speed

### btl_get_mortuary_survival_count

`btl_get_mortuary_survival_count()`

No. 728. Called 3 times in Vesperia.

### btl_clear_status_tc

`btl_clear_status_tc(unit, status)`

No. 729. Called 69 times in Vesperia.

1. `unit` (int): unit in the battle
2. `status` (int): number of the status value; one of [STATUS](#constants-of-status)

### btl_get_mystic_chara_no

`btl_get_mystic_chara_no()`

No. 730. Called 35 times in Vesperia.

### register_stencil_order_effect_group2

`register_stencil_order_effect_group2(effect, arg2, arg3)`

No. 733. Called 10 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### get_clear_flag

`get_clear_flag()`

No. 736. Called 4 times in Vesperia.

### destroy_thread

`destroy_thread(thread)`

No. 740. Called 13 times in Vesperia.

1. `thread` (address): thread handle

### is_thread

`is_thread(thread)`

No. 741. Called 26 times in Vesperia.

1. `thread` (address): thread handle

### btl_destroy_all_effect_mystic

`btl_destroy_all_effect_mystic()`

No. 742. Called 36 times in Vesperia.

### btl_create_actinfo

`btl_create_actinfo(info, priority)`

No. 748. Called once in Vesperia.

1. `info` (int): info; often 14
2. `priority` (int): priority; often 255

### btl_delete_actinfo

`btl_delete_actinfo(act_info_id)`

No. 749. Called once in Vesperia.

1. `act_info_id` (int): act info id

### btl_set_enable_dead_count

`btl_set_enable_dead_count(enable)`

No. 754. Called once in Vesperia.

1. `enable` (int): 1 on, 0 off; often 1

### btl_set_dead_count_target

`btl_set_dead_count_target(count)`

No. 755. Called once in Vesperia.

1. `count` (type unknown): number of entries

### btl_set_change_control_mode

`btl_set_change_control_mode(enable)`

No. 756. Called 116 times in Vesperia.

1. `enable` (int): 1 on, 0 off; often 1, 0

### btl_load_sebank

`btl_load_sebank(se_bank)`

No. 757. Returns `int`: se bank id. Called 31 times in Vesperia.

1. `se_bank` (text): se bank

### btl_is_load_sebank

`btl_is_load_sebank(se_bank_id)`

No. 758. Called 31 times in Vesperia.

1. `se_bank_id` (int): se bank id

### btl_delete_sebank

`btl_delete_sebank(se_bank_id)`

No. 759. Called 60 times in Vesperia.

1. `se_bank_id` (int): se bank id

### btl_fade_out

`btl_fade_out(unit, arg2, frames, packed_color)`

No. 764. Called 63 times in Vesperia.

1. `unit` (type unknown): unit in the battle (guess)
2. `arg2` (int): unknown; often 0
3. `frames` (int): duration in frames (guess); often 4, 60, 32, 15, 16, 30
4. `packed_color` (int): color as one number; 0xffffff is white (guess); often 0xffffff

### btl_fade_in

`btl_fade_in(unit, layer, frames)`

No. 765. Called 111 times in Vesperia.

1. `unit` (int): unit in the battle
2. `layer` (int): layer; often 0
3. `frames` (int): duration in frames; often 8, 16, 4, 24, 15, 32

### btl_is_fix_camera

`btl_is_fix_camera(unit)`

No. 769. Called 19 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_set_encount_camera_enable

`btl_set_encount_camera_enable(enable)`

No. 778. Called 3 times in Vesperia.

1. `enable` (int): 1 on, 0 off; often 0

### btl_set_tutorial_run

`btl_set_tutorial_run(enable)`

No. 782. Called 8 times in Vesperia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_hide_auto_item_request

`btl_hide_auto_item_request(unit)`

No. 788. Called 417 times in Vesperia.

1. `unit` (int): unit in the battle

### get_result_voice_bit_flag

`get_result_voice_bit_flag(flag)`

No. 792. Called 3 times in Vesperia.

1. `flag` (int): flag; often 127, 142, 143

### btl_is_learn_magic_arts

`btl_is_learn_magic_arts(unit, arts)`

No. 793. Called once in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 915

### btl_get_range_party_num

`btl_get_range_party_num(unit, range)`

No. 794. Returns `u32`. Called 139 times in Vesperia.

1. `unit` (int): unit in the battle
2. `range` (float): distance up to which is searched

### btl_get_range_enemy_num

`btl_get_range_enemy_num(unit, range)`

No. 795. Returns `u32`: enemy count. Called 1,677 times in Vesperia.

1. `unit` (int): unit in the battle
2. `range` (float): distance up to which is searched

### btl_get_angle_range_enemy_num

`btl_get_angle_range_enemy_num(unit, dir, angle, range)`

No. 801. Called 147 times in Vesperia.

1. `unit` (int): unit in the battle
2. `dir` (float): direction
3. `angle` (float): angle
4. `range` (float): distance up to which is searched

### _btl_ai_check_guard

`_btl_ai_check_guard(unit, ignore_dir)`

No. 803. Called 139 times in Vesperia.

1. `unit` (int): unit in the battle
2. `ignore_dir` (int): ignore dir; often 0, 1

### _btl_ai_check_guard_magic

`_btl_ai_check_guard_magic(unit)`

No. 804. Called 139 times in Vesperia.

1. `unit` (int): unit in the battle

### _btl_ai_get_magic_arts_id

`_btl_ai_get_magic_arts_id(unit, type_mask, target_mask, flags, check_tp, rates, chains)`

No. 805. Returns `u32`: arts. Called 1,390 times in Vesperia.

1. `unit` (int): unit in the battle
2. `type_mask` (int): type mask
3. `target_mask` (int): target mask
4. `flags` (int): flags
5. `check_tp` (int): check tp; often 1, 0
6. `rates` (address of `ArtsRate`): rates
7. `chains` (int): chains

### _btl_ai_get_request_ovl_level

`_btl_ai_get_request_ovl_level(unit)`

No. 806. Called 139 times in Vesperia.

1. `unit` (int): unit in the battle

### btl_learn_magic_arts

`btl_learn_magic_arts(unit, arts)`

No. 810. Called once in Vesperia.

1. `unit` (int): unit in the battle
2. `arts` (int): arts; often 915

### btl_add_effect_hit_link

`btl_add_effect_hit_link(effect1, effect2)`

No. 813. Called 253 times in Vesperia.

1. `effect1` (address): effect handle
2. `effect2` (address): effect handle

### btl_clear_light_sword_range

`btl_clear_light_sword_range(arg1)`

No. 814. Called once in Vesperia.

1. `arg1` (type unknown): unknown

### btl_add_light_sword_range

`btl_add_light_sword_range(MYSELF, arg2, arg3)`

No. 815. Called 17 times in Vesperia.

1. `MYSELF` (type unknown): MYSELF (guess)
2. `arg2` (int): unknown; often 276, 277, 279, 281, 282, 283
3. `arg3` (float): unknown

### vec_copy

`vec_copy(vec, source)`

No. 822. Called 2 times in Vesperia.

1. `vec` (address of `Vec3`): vector (x, y, z)
2. `source` (address of `Vec3`): address that is copied from

### btl_register_stencil_order_ref_effect

`btl_register_stencil_order_ref_effect(effect, arg2, arg3)`

No. 824. Called 6 times in Vesperia.

1. `effect` (address): effect handle (guess)
2. `arg2` (address): unknown
3. `arg3` (int): unknown; often 0, -1

### set_motion_time

`set_motion_time(chara, channel, time)`

No. 839. Called 3 times in Vesperia.

1. `chara` (int): chara; one of [CHARA](#constants-of-chara)
2. `channel` (int): channel; often 0
3. `time` (float): time

### btl_get_xtm_area_map_num

`btl_get_xtm_area_map_num(area)`

No. 842. Returns `u32`. Called 2 times in Vesperia.

1. `area` (int): area

### btl_get_xtm_area_map_name

`btl_get_xtm_area_map_name(area, index)`

No. 843. Called 2 times in Vesperia.

1. `area` (int): area
2. `index` (int): index

### btl_get_xtm_map_width

`btl_get_xtm_map_width(arg1)`

No. 844. Returns `u32`. Called once in Vesperia.

1. `arg1` (int): unknown

### btl_get_xtm_map_height

`btl_get_xtm_map_height(arg1)`

No. 845. Returns `u32`. Called once in Vesperia.

1. `arg1` (int): unknown

### btl_get_xtm_map_param

`btl_get_xtm_map_param(arg1, arg2, arg3, arg4)`

No. 846. Called 4 times in Vesperia.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown; often 11, 2, 9

### btl_change_map

`btl_change_map(arg1, arg2)`

No. 850. Called once in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 0

### btl_is_change_map

`btl_is_change_map()`

No. 851. Called once in Vesperia.

### btl_get_random_enemy_group_id

`btl_get_random_enemy_group_id(arg1)`

No. 855. Returns `u32`. Called once in Vesperia.

1. `arg1` (int): unknown

### btl_set_mortuary_force_chara

`btl_set_mortuary_force_chara(arg1)`

No. 856. Called once in Vesperia.

1. `arg1` (int): unknown; often 1

### btl_create_enemy_group_request

`btl_create_enemy_group_request(arg1)`

No. 858. Called once in Vesperia.

1. `arg1` (int): unknown

### btl_check_create_remainder_cost

`btl_check_create_remainder_cost()`

No. 859. Called once in Vesperia.

### btl_get_create_remainder_count

`btl_get_create_remainder_count()`

No. 860. Called 2 times in Vesperia.

### btl_set_effect_group_boot_command

`btl_set_effect_group_boot_command(arg1, arg2, arg3)`

No. 861. Called 2 times in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 0, 1
3. `arg3` (address): unknown

### btl_exec_steal_gald

`btl_exec_steal_gald(arg1, arg2)`

No. 862. Called once in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 30

### btl_set_magic_arts_string_value_i

`btl_set_magic_arts_string_value_i(arg1, arg2, arg3, arg4)`

No. 863. Called once in Vesperia.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown

### btl_get_formation_pc

`btl_get_formation_pc(arg1, arg2)`

No. 873. Called 3 times in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown

### btl_get_xtm_tre_param

`btl_get_xtm_tre_param(arg1, arg2)`

No. 877. Called 3 times in Vesperia.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown

### btl_get_xtm_tre_param_f

`btl_get_xtm_tre_param_f(arg1, arg2)`

No. 878. Returns `float`. Called 2 times in Vesperia.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown

### btl_set_xtm_warp_value

`btl_set_xtm_warp_value(arg1)`

No. 879. Called once in Vesperia.

1. `arg1` (type unknown): unknown

### btl_get_xtm_rank

`btl_get_xtm_rank()`

No. 881. Called once in Vesperia.

### btl_get_xtm_map_name

`btl_get_xtm_map_name()`

No. 882. Called once in Vesperia.

### btl_set_scope

`btl_set_scope(arg1, arg2)`

No. 886. Returns `u32`. Called 4 times in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 4

### btl_delete_scope

`btl_delete_scope(arg1)`

No. 887. Called 2 times in Vesperia.

1. `arg1` (type unknown): unknown

### _btl_ai_set_auto_item_request

`_btl_ai_set_auto_item_request(unit, arg2, arg3, arg4)`

No. 888. Called 139 times in Vesperia.

1. `unit` (type unknown): unit in the battle (guess)
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown; often 0

### btl_destroy_effect_group

`btl_destroy_effect_group(arg1)`

No. 892. Called 3 times in Vesperia.

1. `arg1` (address): unknown

### btl_start_extra_camera

`btl_start_extra_camera()`

No. 893. Called once in Vesperia.

### btl_end_extra_camera

`btl_end_extra_camera()`

No. 894. Called 2 times in Vesperia.

### btl_set_fix_param_ex

`btl_set_fix_param_ex(MYSELF, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9, arg10, arg11)`

No. 895. Called 14 times in Vesperia.

1. `MYSELF` (type unknown): MYSELF (guess)
2. `arg2` (int): unknown; often 0, 3, 1, 2
3. `arg3` (int): unknown
4. `arg4` (int): unknown
5. `arg5` (int): unknown
6. `arg6` (float): unknown
7. `arg7` (float): unknown
8. `arg8` (float): unknown
9. `arg9` (float): unknown
10. `arg10` (float): unknown
11. `arg11` (float): unknown

### btl_is_move_extra_camera

`btl_is_move_extra_camera()`

No. 896. Called once in Vesperia.

### btl_set_player_lr

`btl_set_player_lr(arg1)`

No. 898. Called once in Vesperia.

1. `arg1` (int): unknown; often 1

### rand_range

`rand_range(min, max)`

No. 904. Returns `int`: random part. Called once in Vesperia.

1. `min` (int): lowest value; often 180
2. `max` (int): highest value; often 360

### btl_set_camera_off_mode

`btl_set_camera_off_mode(MYSELF, arg2)`

No. 906. Called 8 times in Vesperia.

1. `MYSELF` (type unknown): MYSELF (guess)
2. `arg2` (int): unknown; often 0, 1

### btl_reset_not_item_use

`btl_reset_not_item_use()`

No. 907. Called once in Vesperia.

### btl_reset_escape

`btl_reset_escape()`

No. 908. Called once in Vesperia.

### get_effect_2dp_string_param_ex

`get_effect_2dp_string_param_ex(arg1, arg2)`

No. 910. Returns `void *`. Called 6 times in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 1

### btl_exec_poker

`btl_exec_poker(arg1, arg2, arg3)`

No. 913. Called once in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### btl_set_effect_order_mystic

`btl_set_effect_order_mystic(arg1)`

No. 916. Called 10 times in Vesperia.

1. `arg1` (int): unknown; often 0, 1

### get_target_platform

`get_target_platform()`

No. 917. Called once in Vesperia.

### btl_get_card_data_from_id

`btl_get_card_data_from_id(arg1, arg2)`

No. 919. Called once in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown

### btl_get_card_force_from_id

`btl_get_card_force_from_id(1f)`

No. 920. Called 8 times in Vesperia.

1. `1f` (int): 1f (guess); often 10, 5

### btl_get_card_id_from_list

`btl_get_card_id_from_list(arg1, arg2)`

No. 921. Called once in Vesperia.

1. `arg1` (address): unknown
2. `arg2` (int): unknown

### btl_alloc_chara_no

`btl_alloc_chara_no()`

No. 922. Called 2 times in Vesperia.

### btl_free_chara_no

`btl_free_chara_no(arg1)`

No. 923. Called 3 times in Vesperia.

1. `arg1` (address): unknown

### btl_set_not_item_use_time

`btl_set_not_item_use_time(arg1)`

No. 924. Called 2 times in Vesperia.

1. `arg1` (float): unknown

### btl_set_not_item_use_time_max

`btl_set_not_item_use_time_max(arg1)`

No. 925. Called 2 times in Vesperia.

1. `arg1` (float): unknown

### btl_flush

`btl_flush(arg1, frames, stays, back, packed_color)`

No. 926. Called once in Vesperia.

1. `arg1` (int): unknown; often 0
2. `frames` (int): duration in frames (guess); often 8
3. `stays` (int): stays (guess); often 8
4. `back` (int): back (guess); often 32
5. `packed_color` (int): color as one number; 0xffffff is white (guess); often 0xffffff

### btl_set_result_exp_rate

`btl_set_result_exp_rate(arg1)`

No. 927. Called 3 times in Vesperia.

1. `arg1` (type unknown): unknown

### btl_get_result_exp_rate

`btl_get_result_exp_rate()`

No. 928. Returns `float`. Called 3 times in Vesperia.

### btl_set_result_gald_rate

`btl_set_result_gald_rate(arg1)`

No. 929. Called 3 times in Vesperia.

1. `arg1` (type unknown): unknown

### btl_get_result_gald_rate

`btl_get_result_gald_rate()`

No. 930. Returns `float`. Called 3 times in Vesperia.

### btl_is_enable_use_magic_arts_list

`btl_is_enable_use_magic_arts_list(unit, arts)`

No. 931. Called 565 times in Vesperia.

1. `unit` (type unknown): unit in the battle (guess)
2. `arts` (int): arts (guess); often 1667, 1668

### btl_disp_magic_arts_name_priority

`btl_disp_magic_arts_name_priority(arg1, arg2, arg3)`

No. 932. Called once in Vesperia.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 1454
3. `arg3` (int): unknown; often 1

### btl_disp_magic_arts_string_priority

`btl_disp_magic_arts_string_priority(arg1, arg2, arg3)`

No. 933. Called 2 times in Vesperia.

1. `arg1` (int): unknown; often 0
2. `arg2` (type unknown): unknown
3. `arg3` (int): unknown; often 1

### btl_get_camera_rot

`btl_get_camera_rot(arg1)`

No. 937. Called once in Vesperia.

1. `arg1` (address): unknown

### get_item_request_setting

`get_item_request_setting()`

No. 946. Returns `int`: item request. Called 278 times in Vesperia.

## Other functions

No script calls these.

| No. | Call | |
|---|---|---|
| 3 | `change_map(map_name, x, y, z, dir)` |  |
| 7 | `set_model(chara, chara_def)` |  |
| 10 | `get_pad_rep(pad)` |  |
| 23 | `copy_effect_arg()` |  |
| 24 | `set_effect_arg()` |  |
| 28 | `set_scope(scope_name, points, point_count)` |  |
| 29 | `show_debug(show)` |  |
| 30 | `set_framerate(framerate)` |  |
| 31 | `stop_motion(chara, channel)` |  |
| 32 | `set_map(map_name)` |  |
| 33 | `delete_map()` |  |
| 34 | `load_map(map_name)` |  |
| 35 | `set_map_exclusive(map_name, map_name2, map_name3)` |  |
| 42 | `enemy_encount()` |  |
| 44 | `set_scope_actinfo(scope_name, info, hide_in_demo)` |  |
| 45 | `set_field_camera_angle(angle)` |  |
| 55 | `set_motion_script()` |  |
| 62 | `btl_generate_effect_exec_script(effect)` |  |
| 71 | `message_window(window, type, place, arg4, flags, chara, name, text)` |  |
| 72 | `info_window(window, flags, text)` |  |
| 78 | `get_select()` |  |
| 79 | `get_pad_bit(pad_button)` |  |
| 80 | `set_ladder(ladder, points, dir, arg4, segments)` |  |
| 82 | `set_string()` |  |
| 88 | `register_drag_object(id, size, arg3)` |  |
| 96 | `get_encount_enemy_num()` |  |
| 105 | `get_encount_enemy_id(index)` |  |
| 106 | `register_chara_encount(chara, encount_id, btl_map)` |  |
| 107 | `register_gadget_encount()` |  |
| 108 | `learn_skill(chara, skill)` |  |
| 110 | `btl_is_time_stop()` |  |
| 111 | `set_door(door, pos, dir)` |  |
| 113 | `btl_get_chara_num_from_party_no()` |  |
| 114 | `btl_get_chara_no_from_party_no()` |  |
| 115 | `get_encount_enemy_group_num()` |  |
| 116 | `move_dir(chara, dir, speed, lookat)` |  |
| 119 | `get_current_map()` |  |
| 121 | `set_scope_circle(scope_name, center, radius)` |  |
| 122 | `set_scope_linebox(scope_name, points)` |  |
| 123 | `set_scope_direction(scope_name, dir, range)` |  |
| 125 | `get_window_state()` |  |
| 127 | `set_wall(wall, points, height)` |  |
| 128 | `delete_wall(wall)` |  |
| 129 | `get_dir_v2v(pos, target_pos)` |  |
| 133 | `finish_demo_force()` |  |
| 136 | `get_distance_p2p(chara, target_chara)` |  |
| 138 | `get_distance_v2v_direct()` |  |
| 139 | `is_learn_magic_arts(chara, arts)` |  |
| 140 | `delete_scope(scope_name)` |  |
| 142 | `register_conversation(chara, distance, dir, height, info)` |  |
| 144 | `start_scene(scene_name)` |  |
| 146 | `btl_set_comment()` |  |
| 150 | `btl_assert()` |  |
| 151 | `btl_warning()` |  |
| 152 | `is_learn_skill()` |  |
| 153 | `is_set_skill()` |  |
| 154 | `get_encount_group_num()` |  |
| 155 | `get_encount_group_id(index)` |  |
| 156 | `btl_set_magic_arts_param()` |  |
| 157 | `btl_set_magic_arts_param_f()` |  |
| 159 | `btl_get_magic_arts_param_f()` |  |
| 164 | `btl_check_range_magic_arts()` |  |
| 166 | `abs(value)` |  |
| 171 | `set_balloon(balloon, balloon_type, flags, chara, frames)` |  |
| 172 | `delete_balloon(balloon)` |  |
| 173 | `set_balloon_scale(balloon, scale)` |  |
| 174 | `is_balloon(balloon)` |  |
| 176 | `delete_kk(id)` |  |
| 177 | `get_first_name(chara)` |  |
| 178 | `get_last_name()` |  |
| 179 | `get_pet_name(chara)` |  |
| 180 | `get_full_name(chara)` |  |
| 181 | `set_balloon_direct(balloon, balloon_type, flags, x, y, z, frames)` |  |
| 182 | `reset_balloon()` |  |
| 184 | `delete_treasure(treasure)` |  |
| 187 | `set_scope_height(scope_name, height)` |  |
| 203 | `item_setcount(item, count, unused)` |  |
| 204 | `item_addcount(item, count, unused)` |  |
| 207 | `item_getname(item)` |  |
| 208 | `register_ai(chara, unused)` |  |
| 210 | `is_enable_ai(chara)` |  |
| 211 | `set_enable_ai(chara, enable)` |  |
| 212 | `set_enable_ai_all(enable)` |  |
| 214 | `party_out(chara)` |  |
| 216 | `set_place_name(place_name)` |  |
| 217 | `get_place_name()` |  |
| 219 | `set_move_circle(chara, pos, radius, unused)` |  |
| 220 | `set_move_rect(chara, pos, width, depth, unused)` |  |
| 221 | `set_move_path()` |  |
| 222 | `order_command_ai(chara, command, params, size)` |  |
| 223 | `goto_state_ai(chara, state, unused)` |  |
| 224 | `get_param_ai(chara, param)` |  |
| 225 | `set_param_ai(chara, param, value)` |  |
| 226 | `set_color(color_target, r, g, b, a)` |  |
| 227 | `is_state_ai()` |  |
| 231 | `delete_sorcererring(id)` |  |
| 237 | `music_vol(volume, msec)` |  |
| 239 | `set_debug_comment_ai()` |  |
| 243 | `register_alias_motion_of_ai(chara, unused, motion_name)` |  |
| 244 | `unregister_alias_motion_of_ai()` |  |
| 245 | `get_alias_motion_of_ai()` |  |
| 246 | `set_balloon_move(balloon, x, y)` |  |
| 249 | `set_object_ai(id, unused, unused2, unused3, unused4)` |  |
| 250 | `delete_object_ai()` |  |
| 251 | `set_object_area_circle_ai()` |  |
| 252 | `set_object_area_point_ai()` |  |
| 253 | `get_object_param_ai()` |  |
| 254 | `set_object_param_ai()` |  |
| 255 | `set_balloon_loop_frame(balloon, start_frame, end_frame)` |  |
| 258 | `set_req_value_c(index, value, format)` |  |
| 259 | `set_req_value_s(index, value, format)` |  |
| 260 | `set_req_value_d(index, value, format)` |  |
| 261 | `set_req_value_u(index, value, format)` |  |
| 262 | `set_req_value_f(index, value, format)` |  |
| 263 | `get_free_id()` | returns `int`: character or object (gadget) by its number |
| 265 | `register_command_ai()` |  |
| 266 | `unregister_command_ai()` |  |
| 267 | `reset_command_ai()` |  |
| 268 | `get_command_count_ai()` |  |
| 269 | `get_map_object_param(object_name, object_param)` |  |
| 270 | `get_map_object_pos(object_name, pos)` |  |
| 271 | `reset_fs_se()` |  |
| 272 | `set_fs_se_default()` |  |
| 273 | `set_fs_se(ground, index, se_name, volume)` |  |
| 274 | `set_sitename_param(site_name, shops, shops2)` |  |
| 275 | `delete_sitename()` |  |
| 276 | `voice(voice_id, voice_name, flags)` | returns `int`: character or object (gadget) by its number |
| 277 | `voice_is_play(voice_id)` |  |
| 280 | `set_shopdata(shop, shop_data)` |  |
| 281 | `set_shopitemdata(shop, item)` |  |
| 282 | `boot_shop(shop)` |  |
| 283 | `voice_pack_change(pack)` |  |
| 284 | `set_menu_se_event_sound()` |  |
| 285 | `set_encount_arg(encount_arg)` |  |
| 286 | `get_encount_result()` |  |
| 297 | `set_reflection_offset(chara, offset)` |  |
| 298 | `init_se_menu_event()` |  |
| 299 | `term_se_menu_event()` |  |
| 300 | `se_menu_event_assign_id()` |  |
| 301 | `se_menu_event_entry()` |  |
| 303 | `set_balloon_battle(balloon, balloon_type, flags, chara, text, index, frames)` |  |
| 305 | `set_move_point()` |  |
| 306 | `set_move_chase()` |  |
| 307 | `set_move_escape()` |  |
| 308 | `set_chase()` |  |
| 309 | `set_escape()` |  |
| 310 | `set_voice_ai()` |  |
| 311 | `strncpy(text1, text2, length)` |  |
| 312 | `strncmp(text, text2, length)` |  |
| 313 | `strncat(text, source, length)` |  |
| 316 | `set_town(town)` |  |
| 317 | `set_area_weather(area, weather)` |  |
| 319 | `vibration()` |  |
| 328 | `set_scope_lookat_arc(scope_name, range)` |  |
| 329 | `replace_mapdef(mapdef_name, new_mapdef_name)` |  |
| 330 | `reset_searchtre()` |  |
| 336 | `set_label_ai(chara, label)` |  |
| 337 | `chat(chat_name, flags)` |  |
| 338 | `get_chat_flag(chat_name)` |  |
| 339 | `set_chat_flag(chat_name, value)` |  |
| 340 | `set_savepoint(id, type, x, y, z, unused)` |  |
| 341 | `delete_savepoint()` |  |
| 342 | `mtx_effect_player(mtx, pos, rot, scale)` |  |
| 343 | `mtx_blend()` |  |
| 356 | `btl_set_all_effect_fade()` |  |
| 368 | `register_detach_work(chara, arg2)` |  |
| 369 | `unregister_detach_work()` |  |
| 371 | `get_chat_title(chat_name)` |  |
| 380 | `set_scope_nameinfo(scope_name, string_id, x, y, arg5)` |  |
| 381 | `set_gald(gald)` |  |
| 384 | `set_pc_param(chara, pc_param, value)` |  |
| 385 | `get_pc_param(chara, pc_param)` | returns `int`: depends on argument 2 |
| 386 | `get_party_top()` | returns `int`: leader id, one of [CHARA](#constants-of-chara) |
| 387 | `learn_magic_arts(chara, arts)` |  |
| 388 | `learn_enable_all_magic_arts(chara)` |  |
| 389 | `learn_all_magic_arts(chara)` |  |
| 390 | `register_move_on_npc()` |  |
| 391 | `unregister_move_on_npc(chara)` |  |
| 392 | `delete_scene_charapack()` |  |
| 393 | `learn_all_skill(chara)` |  |
| 394 | `set_wall_box(wall, pos, size, dir)` |  |
| 396 | `get_sorcererring_pos(pos)` |  |
| 397 | `get_y(y, pos, attribute, attribute2, attribute3)` |  |
| 398 | `allget_item()` |  |
| 399 | `movie(movie_name)` |  |
| 400 | `snd_init_start()` |  |
| 403 | `snd_event_finish(msec)` |  |
| 405 | `se_lp_point(track_no, se_name, volume, pos, distance_type, duck)` |  |
| 406 | `se_lp_cone(track_no, se_name, volume, pos, dir, angle_type, distance_type, duck)` |  |
| 407 | `se_lp_dir(track_no, se_name, volume, dir, duck)` |  |
| 409 | `item_getcategory(item)` |  |
| 410 | `minigame(game)` |  |
| 411 | `get_magic_arts_use_count(chara, arts)` |  |
| 412 | `set_magic_arts_use_count(chara, arts, count)` |  |
| 414 | `register_ai_ex(chara, type, unused)` |  |
| 415 | `is_ai(chara)` |  |
| 416 | `is_enable_all_ai()` |  |
| 417 | `set_move_stay()` |  |
| 418 | `set_chase_normal()` |  |
| 419 | `set_move_vertex(chara, points, point_count, arg4)` |  |
| 422 | `set_parts_param()` |  |
| 423 | `set_parts_param_f()` |  |
| 424 | `get_parts_param()` |  |
| 425 | `get_parts_param_f()` |  |
| 427 | `init_effect_parts_common()` |  |
| 428 | `init_effect_parts_polygon()` |  |
| 431 | `register_encount_resume(chara, resume_type, value)` |  |
| 432 | `get_recipe(recipe)` |  |
| 433 | `get_all_recipe()` |  |
| 435 | `se_os_point(se_name, volume, pos, distance_type, duck)` |  |
| 436 | `se_os_cone()` |  |
| 437 | `se_os_dir()` |  |
| 438 | `delete_person_range(first_id, last_id)` |  |
| 439 | `reset_scope()` |  |
| 440 | `reset_scope_circle(scope_name, center, radius)` |  |
| 441 | `reset_scope_linebox()` |  |
| 442 | `get_recipe_name(recipe)` |  |
| 447 | `learn_all_fame(chara)` |  |
| 448 | `learn_fame(chara, fame)` |  |
| 449 | `get_fame_name(fame)` |  |
| 452 | `set_party_top(chara)` |  |
| 453 | `number_window(window, flags, title, numbers, count)` |  |
| 454 | `get_result_number_window(numbers, count)` |  |
| 455 | `register_chara_debug_tag(chara, text)` |  |
| 456 | `unregister_chara_debug_tag()` |  |
| 457 | `se_lp_line(track_no, se_name, volume, pos, pos2, distance_type, duck)` |  |
| 458 | `snd_sp_event(event, msec, unused, unused2, unused3, unused4, unused5)` |  |
| 460 | `set_window_voice_interval()` |  |
| 468 | `boot_menu(boot_data)` |  |
| 469 | `boot_load()` |  |
| 470 | `boot_save()` |  |
| 473 | `set_encount_music(slot, music_name)` |  |
| 474 | `set_encount_music_default(slot, music_name)` |  |
| 475 | `unregister_drag_object(id)` |  |
| 477 | `set_motion_alias()` |  |
| 478 | `reverb_off()` |  |
| 479 | `reverb_set(reverb_type, depth)` |  |
| 480 | `set_situation(situation, enable)` |  |
| 481 | `set_test_play_point(unused)` |  |
| 482 | `SetSynopsisMain()` |  |
| 483 | `SetSynopsisSub()` |  |
| 484 | `get_mg2_param(mg2_param)` |  |
| 485 | `set_mg2_param(mg2_param, value)` |  |
| 486 | `set_fs_effect_custom(ground, effect_name, index)` |  |
| 488 | `get_balloon_free_id()` |  |
| 489 | `set_chara_debug_tag_user_string(chara, text)` |  |
| 493 | `register_stencil_order_chara_value()` |  |
| 494 | `unregister_stencil_order_chara()` |  |
| 496 | `register_stencil_order_effect_value()` |  |
| 498 | `unregister_stencil_order_effect()` |  |
| 503 | `set_window_input_wait_frame(window, frames)` |  |
| 504 | `start_screen_capture(flags)` |  |
| 505 | `end_screen_capture()` |  |
| 507 | `mtx_inverse(arg1, id)` |  |
| 509 | `btl_get_pad_button_repeat()` |  |
| 511 | `set_select(window, index)` |  |
| 512 | `set_select_page_and_no()` |  |
| 515 | `quake3d(power, power2, interval, time)` |  |
| 517 | `vec_hermite(vec, vec1, vec2, vec3, vec4, rate)` |  |
| 518 | `get_window_param(window, window_param)` | returns `int`: depends on argument 2 |
| 523 | `btl_reset_bone_hide()` |  |
| 526 | `get_chat_info(chat_name, chat_info)` |  |
| 527 | `set_battlebook_flag(book)` |  |
| 528 | `set_battlebook_flag_all()` |  |
| 529 | `set_comp_level(level)` |  |
| 530 | `set_all_synopsis(enable)` |  |
| 531 | `btl_set_mystic_ground_enable()` |  |
| 535 | `get_part_of_directional_light()` |  |
| 536 | `set_part_of_directional_light()` |  |
| 540 | `set_rotate_bone(chara, bone, rot, time)` |  |
| 541 | `btl_is_learn_skill()` |  |
| 548 | `get_result_number_window_input()` |  |
| 556 | `get_fame_point()` |  |
| 560 | `set_fieldcontinent_no(continent, enable)` |  |
| 562 | `get_camera_axis()` |  |
| 563 | `set_mys_map(show)` |  |
| 565 | `reset_lookat(chara, frames)` |  |
| 567 | `boot_scene_name()` |  |
| 568 | `get_scene_name()` |  |
| 573 | `set_screen_blur_rotate()` |  |
| 575 | `set_screen_blur_color()` |  |
| 576 | `get_v2v_axis(x_axis, y_axis, z_axis, pos, target_pos)` |  |
| 583 | `boot_grade_shop()` |  |
| 584 | `set_enm_book()` |  |
| 585 | `set_all_enm_book()` |  |
| 586 | `set_enm_encount()` |  |
| 587 | `set_all_enm_encount()` |  |
| 588 | `set_world_map(index)` |  |
| 589 | `set_all_world_map()` |  |
| 590 | `delete_ladder(ladder)` |  |
| 591 | `get_window_env_param()` |  |
| 592 | `set_window_env_param(window_env, value)` |  |
| 593 | `set_btl_rank_enable(rank, enable)` |  |
| 594 | `get_btl_rank_enable()` |  |
| 595 | `reset_footsteps_se_vol()` |  |
| 597 | `push_order(slot)` |  |
| 598 | `pop_order(slot, keep)` |  |
| 599 | `set_party_data(party_data, value)` |  |
| 600 | `add_party_data(party_data, value)` |  |
| 601 | `get_party_data(party_data)` |  |
| 602 | `set_sate_not_open_menu(value)` |  |
| 606 | `btl_get_cursor_draw()` |  |
| 607 | `set_field_ship_position(x, y, z, dir)` |  |
| 608 | `get_world_map(index)` |  |
| 609 | `btl_check_effect_magic_arts()` |  |
| 627 | `get_bone_matrix(mtx, chara, bone)` |  |
| 628 | `get_item_book_rate()` |  |
| 629 | `get_enm_book_rate()` |  |
| 630 | `get_world_map_rate(region)` |  |
| 632 | `btl_set_effect_group_param_f()` |  |
| 633 | `set_fs_se_fix_chara(chara, se_name, volume)` |  |
| 634 | `delete_footmark()` |  |
| 635 | `set_fame(chara, fame)` |  |
| 636 | `get_tre_param(kind)` |  |
| 637 | `get_map_progress(kind)` |  |
| 639 | `delete_sebank(slot)` |  |
| 640 | `set_vsigauge(show)` |  |
| 642 | `boot_load_ex_new()` |  |
| 643 | `check_load()` |  |
| 646 | `init_party_data()` |  |
| 648 | `get_grade_bit_flag(flag)` |  |
| 649 | `get_chat_env(chat_env)` |  |
| 650 | `set_chat_env(chat_env, value)` |  |
| 652 | `btl_check_boss_battle()` |  |
| 654 | `get_dead_last_pc()` |  |
| 655 | `set_fs_se_ex()` |  |
| 656 | `btl_sleep_reverb()` |  |
| 657 | `btl_wakeup_reverb()` |  |
| 658 | `add_window_string(window, text)` |  |
| 659 | `strrep(text, from, to, count, reverse)` |  |
| 662 | `change_window_page()` |  |
| 663 | `get_magic_arts_name(arts)` |  |
| 664 | `get_skill_name(skill)` |  |
| 665 | `check_dead_ll_enemy(enemy)` |  |
| 666 | `select_window_ex(window, flags, title, help, text)` |  |
| 667 | `change_window_string(window, text)` |  |
| 668 | `item_window(window, flags, title, text, text2, text3, items, count)` |  |
| 669 | `set_shop_tutorial(enable)` |  |
| 670 | `btl_set_battle_bgm_volume()` |  |
| 671 | `set_dead_ll_enemy(enemy, unused)` |  |
| 673 | `reset_debug_tag()` |  |
| 674 | `intersect(hit, points, count, pos, polygon)` |  |
| 676 | `set_skill(chara, skill)` |  |
| 679 | `btl_disp_auto_item_request(unit, item, target_unit)` |  |
| 682 | `get_effect_calc()` |  |
| 685 | `btl_set_skill_param()` |  |
| 686 | `btl_set_skill_param_f()` |  |
| 691 | `get_treinfo(kind)` |  |
| 693 | `set_ladder_se(ladder, se_type)` |  |
| 694 | `set_door_se(door, se_type, volume)` |  |
| 695 | `get_maxitemcount(item)` |  |
| 696 | `btl_start_system_degenerate_bg()` |  |
| 697 | `btl_end_system_degenerate_bg()` |  |
| 698 | `btl_start_system_degenerate_chara()` |  |
| 699 | `btl_end_system_degenerate_chara()` |  |
| 701 | `get_balloon_param()` |  |
| 702 | `set_balloon_param(balloon, balloon_param, value)` |  |
| 703 | `enum_window_free_id(index)` |  |
| 704 | `enum_balloon_free_id()` |  |
| 713 | `btl_get_result_process_stop()` |  |
| 723 | `number_window_ex(window, flags, title, numbers, count, text)` |  |
| 724 | `get_now_result_number_window(numbers, index, decide, unused)` |  |
| 727 | `btl_get_bg_layer_speed()` |  |
| 731 | `get_z_stencil_order_effect()` |  |
| 732 | `set_status_trouble(chara, status)` |  |
| 734 | `set_savepoint_index(id, index)` |  |
| 735 | `set_clear_flag(flag)` |  |
| 737 | `get_load_data_clear_flag()` |  |
| 738 | `btl_printf()` |  |
| 739 | `craft_window(window, flags, title, items, count, unused, unused2)` |  |
| 743 | `add_window_string_by_id(window, string_id, prefix, suffix)` |  |
| 744 | `add_window_string_ex(window, text, prefix, suffix)` |  |
| 745 | `btl_get_magic_arts_tp_cost()` |  |
| 746 | `delete_door(door)` |  |
| 747 | `change_act_pos(x, y)` |  |
| 750 | `is_learn_fame(chara, fame)` |  |
| 751 | `get_itemtext(item)` |  |
| 752 | `get_cook_level(chara, recipe)` |  |
| 753 | `set_cook_level_max_all()` |  |
| 760 | `enum_dl_chat(index, unused)` |  |
| 761 | `get_chat_flag_by_unique(chat)` |  |
| 762 | `set_chat_flag_by_unique(chat, value)` |  |
| 763 | `strstr(text, text2)` | returns `int`: 1 if found |
| 766 | `btl_get_magic_effect_count()` |  |
| 767 | `btl_get_magic_effect_param()` |  |
| 768 | `btl_get_magic_effect_param_f()` |  |
| 770 | `is_learn_recipe(recipe)` |  |
| 771 | `get_recipe_max()` |  |
| 772 | `get_recipe_id(index)` |  |
| 773 | `allclear_item()` |  |
| 774 | `push_itemcount()` |  |
| 775 | `pop_itemcount()` |  |
| 776 | `get_env_ai()` |  |
| 777 | `set_env_ai(ai_env, value)` |  |
| 779 | `set_forbit_special_flag(enable)` |  |
| 780 | `set_cook_level(chara, recipe, level)` |  |
| 781 | `set_recipe(recipe, enable)` |  |
| 783 | `btl_check_boost_magic_arts()` |  |
| 784 | `set_is_cook(value)` |  |
| 785 | `set_is_camp(value)` |  |
| 786 | `delete_barrier()` |  |
| 787 | `set_grade_bit_flag(flag, value)` |  |
| 789 | `get_comp_level()` |  |
| 790 | `delete_scenario_charapack()` |  |
| 791 | `set_result_voice_bit_flag()` |  |
| 796 | `btl_get_range_chara_num()` |  |
| 797 | `btl_get_angle_party_num()` |  |
| 798 | `btl_get_angle_enemy_num()` |  |
| 799 | `btl_get_angle_chara_num()` |  |
| 800 | `btl_get_angle_range_party_num()` |  |
| 802 | `btl_get_angle_range_chara_num()` |  |
| 807 | `set_magic_arts(chara, slot, arts)` |  |
| 808 | `get_magic_arts()` |  |
| 809 | `is_change_party_top()` |  |
| 811 | `btl_clear_effect_rbm()` |  |
| 812 | `btl_clear_effect_ebm()` |  |
| 816 | `create_npc(index, kind, flags)` |  |
| 817 | `delete_npc(id)` |  |
| 818 | `get_npc_env(npc_env)` |  |
| 819 | `set_npc_env(npc_env, value)` |  |
| 820 | `get_npc_param(id, npc_param)` |  |
| 821 | `set_npc_param(id, npc_param, value)` |  |
| 823 | `vec_set(vec, x, y, z)` |  |
| 825 | `is_magic_arts_id(arts)` |  |
| 826 | `is_use_magic_arts(chara, arts)` |  |
| 827 | `forget_magic_arts(chara, arts)` |  |
| 828 | `forget_all_magic_arts(chara)` |  |
| 829 | `get_magic_arts_name_no_rubi(arts)` |  |
| 830 | `order_npc_command(command, args, size)` |  |
| 831 | `get_magic_arts_data_num()` |  |
| 832 | `get_magic_arts_id_from_index(index)` |  |
| 833 | `get_npc_string(id, kind)` |  |
| 834 | `set_npc_string()` |  |
| 835 | `get_item_by_category(category, count, add)` |  |
| 836 | `get_item_by_category2(category, count, add)` |  |
| 837 | `is_map_object(object_name)` |  |
| 838 | `is_npc(id)` |  |
| 840 | `get_motion_time(chara, channel)` |  |
| 841 | `btl_get_xtm_area_num()` |  |
| 847 | `btl_get_xtm_map_param_f()` |  |
| 848 | `set_symbol_encount_param(symbol_param, value)` |  |
| 849 | `get_symbol_encount_param()` |  |
| 852 | `boot_config()` |  |
| 853 | `get_treasure_param()` |  |
| 854 | `set_treasure_param()` |  |
| 857 | `btl_get_mortuary_force_chara()` |  |
| 864 | `set_treasure_box(index, flags, unused)` |  |
| 865 | `set_treasure_box_by_id(id, flags, unused)` |  |
| 866 | `set_treasure_box_by_data(id, treasure, items, count, flags)` |  |
| 867 | `get_treasure_env(treasure_env)` |  |
| 868 | `set_treasure_env()` |  |
| 869 | `set_search_box(index, flags, unused)` |  |
| 870 | `set_search_box_by_id()` |  |
| 871 | `get_treasure_flag()` |  |
| 872 | `set_treasure_flag(kind, treasure, value)` |  |
| 874 | `get_treasure_file_data(kind, param, index)` |  |
| 875 | `execute_treasure_box()` |  |
| 876 | `execute_treasure_box_by_data(items, count, flags)` |  |
| 880 | `btl_get_xtm_warp_value()` |  |
| 883 | `enum_npc_chara_no(kind, index, unused)` |  |
| 884 | `get_npc_file_data(kind, param, index, index2, data)` |  |
| 885 | `get_npc_file_data_by_id(kind, param, id, index, data)` |  |
| 889 | `create_npc_by_id_ex(id, kind, npc_id, flags, x, y, z)` |  |
| 890 | `get_npc_field_area_data(param, area, unused)` |  |
| 891 | `get_ground_angle(ground_angle, pos, angle)` |  |
| 897 | `set_pos_ex(chara, pos, hit, on_ground, arg5)` |  |
| 899 | `get_pad_stick(pad, pad_stick)` |  |
| 900 | `get_ground_normal(normal, pos)` |  |
| 901 | `register_npc(chara, kind, label, flags)` |  |
| 902 | `get_npc_file_data_by_label(kind, param, label, index, data)` |  |
| 903 | `unregister_npc(chara)` |  |
| 905 | `is_motion(chara)` |  |
| 909 | `start_item_infomation(items, count, unused)` |  |
| 911 | `get_effect_2dp_string_length_ex()` |  |
| 912 | `boot_sound_theater()` |  |
| 914 | `set_camera_pause(pause)` |  |
| 915 | `get_gadget_arg_ex(id, index)` |  |
| 918 | `set_minigame_pause(pause)` |  |
| 934 | `btl_disp_magic_arts_name_priority_frame()` |  |
| 935 | `btl_disp_magic_arts_string_priority_frame()` |  |
| 936 | `get_clear_tougi30_time()` |  |
| 938 | `get_string_count(text)` |  |
| 939 | `create_npc_by_label(label, kind, flags)` |  |
| 940 | `btl_set_mystic_bg_ground_clip()` |  |
| 941 | `get_motion_totaltime(chara, channel)` |  |
| 942 | `get_snowboard_buffer(index)` |  |
| 943 | `get_snowboard_buffer_size()` |  |
| 944 | `set_snowboard_buffer(index)` |  |
| 945 | `request_upload_leader_board(leader_board)` |  |
| 947 | `btl_get_debug_param()` |  |
| 948 | `get_field_map_dog_develop_id()` |  |
| 949 | `set_field_map_dog_develop_id(index, develop_id)` |  |
| 950 | `get_world_map_data()` |  |
| 951 | `set_world_map_data(index, open)` |  |
| 952 | `get_baction_floor()` |  |
| 953 | `set_baction_floor(floor, open)` |  |
| 954 | `get_field_map_env(map_env)` |  |
| 955 | `get_item_count(item_id)` |  |
| 956 | `set_item_count(item, count, flags)` |  |
| 957 | `add_item_count(item, count, flags)` |  |
| 958 | `get_item_param()` |  |
| 959 | `get_item_string()` |  |
| 960 | `btl_call_debug_function(unused)` |  |
| 961 | `vec_length_sq(vec)` | returns `int`: length sq |
| 962 | `is_treasure()` |  |
| 963 | `enum_treasure_id(kind, index, treasure_id)` |  |
| 964 | `get_treasure_position(kind, id, pos)` |  |
| 965 | `get_synopsis_id(synopsis)` |  |
| 966 | `set_synopsis_id(synopsis, value)` |  |
| 967 | `get_synopsis_param(synopsis, param)` |  |
| 968 | `gen_uid_from_ptr(ptr)` |  |
| 969 | `is_initial_chunk_loaded()` |  |
| 970 | `delete_person_blocking()` |  |
| 971 | `get_audio_lang()` |  |
| 972 | `get_mouse_position()` |  |
| 973 | `is_mouse_activated()` |  |
| 974 | `set_logo_step()` |  |

## Constants

Longer lists are in `hosts/vesperia_constants.txt`.

### Constants of BONE

`BONE_ROOT` = 4096, `BONE_SPINE` = 4115, `BONE_NECK` = 4116, `BONE_HEAD` = 4117

### Constants of BTL_PARAM

`BTL_PARAM_UNIT` = 2, `BTL_PARAM_PARTY` = 3, `BTL_PARAM_CONTROL_MODE` = 4, `BTL_PARAM_LEADER` = 5, `BTL_PARAM_STATE` = 6, `BTL_PARAM_STATE_PREV` = 7, `BTL_PARAM_NEAREST_ENEMY` = 8, `BTL_PARAM_FARTHEST_ENEMY` = 9, `BTL_PARAM_LEADER_TARGET` = 10, `BTL_PARAM_FREE_ENEMY` = 11, `BTL_PARAM_MAX_LEVEL_ENEMY` = 12, `BTL_PARAM_MIN_HP_ENEMY` = 13, `BTL_PARAM_MIN_HP_ATTACKER` = 14, `BTL_PARAM_MAGIC_ENEMY` = 15, `BTL_PARAM_RANDOM_ENEMY` = 17, `BTL_PARAM_TARGET` = 18, `BTL_PARAM_MOTION` = 19, `BTL_PARAM_MOTION_SPEED` = 20, `BTL_PARAM_MOTION_TIME` = 21, `BTL_PARAM_MOTION_LENGTH` = 22, `BTL_PARAM_MOTION_END` = 23, `BTL_PARAM_ATTACK_STATUS` = 24, `BTL_PARAM_ENABLE_INPUT` = 25, `BTL_PARAM_ENABLE_CANCEL` = 26, `BTL_PARAM_FLAG_SET` = 27, `BTL_PARAM_FLAG_CLEAR` = 28, `BTL_PARAM_IN_AIR` = 29, `BTL_PARAM_ATTACK_COUNT` = 30, `BTL_PARAM_AIR_ATTACK_COUNT` = 31, `BTL_PARAM_FREE_RUN_ATTACK_COUNT` = 32, `BTL_PARAM_ARTS_COUNT` = 33, `BTL_PARAM_COLLISION` = 34, `BTL_PARAM_ENABLE_HIT` = 35, `BTL_PARAM_ENABLE_GRAVITY` = 36, `BTL_PARAM_SPEED_X` = 37, `BTL_PARAM_SPEED_Y` = 38, `BTL_PARAM_ACCEL_X` = 39, `BTL_PARAM_ACCEL_Y` = 40, `BTL_PARAM_GRAVITY` = 41, `BTL_PARAM_BRAKE` = 42 and 58 more

### Constants of CHARA

`CHARA_YURI` = 1, `CHARA_ESTELLE` = 2, `CHARA_KAROL` = 3, `CHARA_RITA` = 4, `CHARA_RAVEN` = 5, `CHARA_JUDITH` = 6, `CHARA_REPEDE` = 7, `CHARA_FLYNN` = 8, `CHARA_PATTY` = 9

### Constants of CHARA_PARAM

`CHARA_PARAM_DIR` = 1, `CHARA_PARAM_RADIUS` = 4, `CHARA_PARAM_DRAW_DISTANCE` = 5, `CHARA_PARAM_NO_COLLISION` = 6, `CHARA_PARAM_NO_GROUND` = 7, `CHARA_PARAM_MOVE_SPEED` = 8, `CHARA_PARAM_SPEED` = 9, `CHARA_PARAM_LOOKAT` = 10, `CHARA_PARAM_SCALE` = 11, `CHARA_PARAM_SCALE_X` = 12, `CHARA_PARAM_SCALE_Y` = 13, `CHARA_PARAM_SCALE_Z` = 14, `CHARA_PARAM_ACTIVE` = 15, `CHARA_PARAM_VISIBLE` = 16, `CHARA_PARAM_TURN_SPEED` = 17, `CHARA_PARAM_CULLING` = 19, `CHARA_PARAM_FADE` = 20, `CHARA_PARAM_PAUSE` = 21, `CHARA_PARAM_COLOR_R` = 23, `CHARA_PARAM_COLOR_G` = 24, `CHARA_PARAM_COLOR_B` = 25, `CHARA_PARAM_COLOR_A` = 26, `CHARA_PARAM_GROUND_Y` = 27, `CHARA_PARAM_HUE` = 28, `CHARA_PARAM_SATURATION` = 29, `CHARA_PARAM_BRIGHTNESS` = 30, `CHARA_PARAM_HUE2` = 31, `CHARA_PARAM_SATURATION2` = 32, `CHARA_PARAM_BRIGHTNESS2` = 33, `CHARA_PARAM_LOOKAT_RATE` = 34

### Constants of EFFECT_GROUP_PARAM

`EFFECT_GROUP_PARAM_UNIT` = 0

### Constants of EFFECT_PARAM

`EFFECT_PARAM_COLOR_PATTERN` = 0, `EFFECT_PARAM_UNIT` = 1, `EFFECT_PARAM_ATTACK_STATUS` = 2, `EFFECT_PARAM_DELETE_TYPE` = 3, `EFFECT_PARAM_DELETE_FRAMES` = 4, `EFFECT_PARAM_LIFE` = 5, `EFFECT_PARAM_HIT_DELETE` = 6, `EFFECT_PARAM_NO_HIT` = 7, `EFFECT_PARAM_MOVE_FLAGS` = 12, `EFFECT_PARAM_MTX` = 13, `EFFECT_PARAM_DIR` = 14, `EFFECT_PARAM_SPEED` = 15, `EFFECT_PARAM_ACCEL` = 16, `EFFECT_PARAM_GRAVITY` = 17, `EFFECT_PARAM_SPEED_MAX` = 18, `EFFECT_PARAM_ATTACH_FLAGS` = 19, `EFFECT_PARAM_BONE` = 20, `EFFECT_PARAM_ATTACH_FRAMES` = 21, `EFFECT_PARAM_HOMING_FLAGS` = 22, `EFFECT_PARAM_HOMING_RANGE` = 23, `EFFECT_PARAM_HOMING_TURN` = 24, `EFFECT_PARAM_HOMING_FRAMES` = 25, `EFFECT_PARAM_HIT_DELETE_COUNT` = 26, `EFFECT_PARAM_LINK_EFFECT` = 33, `EFFECT_PARAM_COLOR_R` = 36, `EFFECT_PARAM_COLOR_G` = 37, `EFFECT_PARAM_COLOR_B` = 38, `EFFECT_PARAM_COLOR_A` = 39, `EFFECT_PARAM_HIT_EFFECT_ID` = 40, `EFFECT_PARAM_HIT_ATTACK_STATUS` = 41, `EFFECT_PARAM_HIT_EFFECT` = 42, `EFFECT_PARAM_ARTS_ID` = 44, `EFFECT_PARAM_ATTACH_EFFECT` = 45, `EFFECT_PARAM_NO_COLOR_PATTERN` = 46, `EFFECT_PARAM_BONE2` = 47, `EFFECT_PARAM_TARGET` = 48, `EFFECT_PARAM_HOMING_TARGET` = 49, `EFFECT_PARAM_TARGET_COLOR` = 52, `EFFECT_PARAM_HIT_EFFECT_GROUP` = 55, `EFFECT_PARAM_POS_X` = 56 and 3 more

### Constants of ENV

`ENV_RANK` = 2, `ENV_HEAL` = 15, `ENV_FADE` = 16, `ENV_SAVE_POINT` = 20, `ENV_MOVIE_TIME` = 34

### Constants of GAME_STATE

`GAME_STATE_BATTLE` = 2, `GAME_STATE_MENU` = 3, `GAME_STATE_MOVIE` = 4, `GAME_STATE_DEBUG` = 8, `GAME_STATE_DEMO` = 11, `GAME_STATE_MAPACTION` = 12, `GAME_STATE_PUBLICITY` = 19, `GAME_STATE_EVENT_SKIP` = 30, `GAME_STATE_FREE` = 1024

### Constants of LAYER_PARAM

`LAYER_PARAM_VISIBLE` = 1, `LAYER_PARAM_FRAME` = 2, `LAYER_PARAM_FRAME_COUNT` = 4, `LAYER_PARAM_SPEED` = 5

### Constants of MAP_EFFECT

`MAP_EFFECT_FOG` = 0, `MAP_EFFECT_LIGHT` = 1, `MAP_EFFECT_POST` = 2

### Constants of REQUEST

`REQUEST_WALK` = 2, `REQUEST_RUN` = 4, `REQUEST_JUMP` = 16, `REQUEST_GUARD` = 32, `REQUEST_ARTS` = 512, `REQUEST_DAMAGE` = 1024, `REQUEST_RECOVER` = 2048, `REQUEST_MOVE_POS` = 65536

### Constants of STATUS

`STATUS_POISON` = 1, `STATUS_TP_DRAIN` = 2, `STATUS_PARALYSIS` = 3, `STATUS_STONE` = 4, `STATUS_SEAL` = 6

### Constants of TACTICS

`TACTICS_TARGET` = 0, `TACTICS_ACTION` = 3, `TACTICS_ITEM` = 5

### Constants of WAIT

`WAIT_FRAME` = 1, `WAIT_BATTLE` = 4, `WAIT_WINDOW` = 5, `WAIT_MOVE` = 6, `WAIT_LOAD` = 7, `WAIT_CAMERA` = 8, `WAIT_TURN` = 9, `WAIT_FADE` = 11, `WAIT_SCENE` = 12, `WAIT_BALLOON` = 13, `WAIT_MAP_MOTION` = 14, `WAIT_MOTION` = 15, `WAIT_WINDOW_PAGE` = 16, `WAIT_CHAT` = 17, `WAIT_CROSSFADE` = 18, `WAIT_MOVIE` = 20, `WAIT_MUSIC` = 21, `WAIT_MENU` = 26, `WAIT_SE` = 27, `WAIT_SEBANK` = 28, `WAIT_MAP` = 29, `WAIT_TREASURE` = 33, `WAIT_PERSON_LOAD` = 35

### Constants of WINDOW_PARAM

`WINDOW_PARAM_PLACE` = 1, `WINDOW_PARAM_SELECT` = 7, `WINDOW_PARAM_DECIDE` = 28, `WINDOW_PARAM_CANCEL` = 29
