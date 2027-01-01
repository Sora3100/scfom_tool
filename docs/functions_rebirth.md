# Functions of the scripts: Tales of Rebirth

Made by `tools/function_docs.py`; change `hosts/signatures.txt` or `hosts/arguments.txt` instead of this file.

- **(guess)**: the name is only concluded from what the scripts pass. Without it, it comes from the game's code
  or from what the function is known to do.
- **[argument]**, **optional**: some calls leave it out.
- **often**: the most common numbers in the scripts. **unknown**: nothing points to a meaning.
- **address**: the script passes `&variable` or an array.

The scripts use 85 of the functions, with 203 arguments: 100 known, 28 guessed, 75 unknown.

Contents: [used functions](#used-functions), [other functions](#other-functions), [constants](#constants)

## Used functions

### printf

`printf(format, ...)`

No. 0. Returns `void`. Called 3 times in Rebirth.

1. `format` (text): text with printf placeholders such as %d and %s (guess)
2. further arguments: the values for the placeholders in the text

### wait

`wait(wait, value)`

No. 1. Called 1,062 times in Rebirth.

1. `wait` (int): what is waited for; one of [WAIT](#constants-of-wait)
2. `value` (int): depends on argument 1; often 1, 30, 60, 120, 10, 240

### exec_local

`exec_local(callback, ...)`

No. 2. Returns `int`: thread handle. Called 138 times in Rebirth.

1. `callback` (type unknown): function that is started as a thread or called later
2. further arguments: given to the started function

### exec_global

`exec_global(script, ...)`

No. 3. Returns `int`: thread handle. Called 126 times in Rebirth.

1. `script` (int): name or number of the script that is started; often 4, 1, 14, 13, 10, 7
2. further arguments: given to the started function

### rand

`rand(max)`

No. 5. Returns `int`: random part. Called 254 times in Rebirth.

1. `max` (int): highest value; often 360, 255, 180, 5, 100, 2

### get_bit_shift

`get_bit_shift(arg1, arg2)`

No. 6. Called 2 times in Rebirth.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### get_bit_count

`get_bit_count(value)`

No. 7. Called 4 times in Rebirth.

1. `value` (int): new value (guess)

### memcpy

`memcpy(buffer, source, size)`

No. 8. Returns `void`. Called 4 times in Rebirth.

1. `buffer` (address): address of memory, filled in by the function
2. `source` (int): address that is copied from
3. `size` (int): size in bytes; often 448

### create_effect

`create_effect(effect)`

No. 10. Returns `int`: effect handle. Called 301 times in Rebirth.

1. `effect` (address): effect handle, filled in by the function

### create_hit

`create_hit(arg1)`

No. 11. Returns `int`: hit. Called 52 times in Rebirth.

1. `arg1` (address): unknown

### destroy_id_2

`destroy_id_2(id)`

No. 12. Called 174 times in Rebirth.

1. `id` (int): character or object (gadget) by its number

### get_chara_param

`get_chara_param(chara_id, param)`

No. 16. Called 90 times in Rebirth.

1. `chara_id` (int): character
2. `param` (int): number of the setting; often 6, 16, 0, 10, 3, 1

### set_chara_param

`set_chara_param(chara_id, param, value)`

No. 17. Called 212 times in Rebirth.

1. `chara_id` (int): character
2. `param` (int): number of the setting; often 0, 7, 6, 0x100000a, 19, 1
3. `value` (int): new value (guess); often 1, 0, 3, -1, 5, 2

### get_hit_param

`get_hit_param(hit, param)`

No. 18. Called 4 times in Rebirth.

1. `hit` (int): hit (guess)
2. `param` (int): number of the setting (guess); often 0

### set_hit_param

`set_hit_param(hit, param, value)`

No. 19. Called 2 times in Rebirth.

1. `hit` (int): hit (guess)
2. `param` (int): number of the setting (guess); often 2
3. `value` (int): new value (guess); often -10

### get_field_param

`get_field_param(x, z, arg3)`

No. 20. Called 36 times in Rebirth.

1. `x` (float): position on the x axis
2. `z` (float): position on the z axis
3. `arg3` (int): unknown; often 0, 1, 3

### set_field_param

`set_field_param(x, z, arg3, arg4, arg5)`

No. 21. Called 18 times in Rebirth.

1. `x` (float): position on the x axis
2. `z` (float): position on the z axis
3. `arg3` (int): unknown; often 8, 0x80000, 65536, 0
4. `arg4` (float): unknown
5. `arg5` (int): unknown; often 0, 480, -1

### is_id

`is_id(id)`

No. 22. Called 40 times in Rebirth.

1. `id` (int): character or object (gadget) by its number

### create_item

`create_item(item_id, pos)`

No. 23. Called 36 times in Rebirth.

1. `item_id` (int): item; often 0, 1, 12, 3, 4, 9
2. `pos` (address): address of a position (x, y, z); often 0

### get_macro_result

`get_macro_result(thread)`

No. 24. Returns `int`: result. Called 46 times in Rebirth.

1. `thread` (int): thread handle

### set_field_color

`set_field_color(arg1, arg2, arg3, life)`

No. 25. Called 18 times in Rebirth.

1. `arg1` (int): unknown; often 32, 64, 112, 128, 48, 80
2. `arg2` (int): unknown; often 64, 32, 128, 144, 80
3. `arg3` (int): unknown; often 64, 128, 96, 144, 72
4. `life` (int): life (guess); often -1, 0, 1, 480

### get_position_id

`get_position_id(chara_id)`

No. 26. Returns `int`: address of a position (x, y, z). Called 108 times in Rebirth.

1. `chara_id` (int): character

### get_position_2d

`get_position_2d(pos)`

No. 27. Returns `int`: address of a position on the screen (x, y). Called 8 times in Rebirth.

1. `pos` (int): address of a position (x, y, z)

### get_effect_param

`get_effect_param(effect, param)`

No. 28. Called 64 times in Rebirth.

1. `effect` (int): effect handle
2. `param` (int): number of the setting; often 8, 3, 7, 0, 10

### get_chara_param_f

`get_chara_param_f(chara_id, param)`

No. 29. Called 2 times in Rebirth.

1. `chara_id` (int): character
2. `param` (int): number of the setting; often 4

### set_chara_param_f

`set_chara_param_f(chara_id, param, value)`

No. 30. Called 18 times in Rebirth.

1. `chara_id` (int): character
2. `param` (int): number of the setting; often 4
3. `value` (float): new value (guess)

### rot_vector

`rot_vector(vec, rot)`

No. 31. Returns `void`. Called 32 times in Rebirth.

1. `vec` (address): address of a vector (x, y, z), filled in by the function
2. `rot` (address): address of a rotation (x, y, z)

### check_boot_item

`check_boot_item(arg1)`

No. 32. Called 16 times in Rebirth.

1. `arg1` (type unknown): unknown

### set_field_observe

`set_field_observe(chara_id, arg2)`

No. 33. Called 32 times in Rebirth.

1. `chara_id` (int): character (guess); often 0
2. `arg2` (int): unknown; often -1, 0

### set_pause

`set_pause(pause)`

No. 34. Called 18 times in Rebirth.

1. `pause` (int): 1 paused, 0 running; often 8, 0, 10, 11, 24, 9

### enable_pause

`enable_pause(arg1, arg2)`

No. 35. Returns `void`. Called 6 times in Rebirth.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 0, 1

### open_menu

`open_menu(arg1, arg2)`

No. 36. Returns `void`. Called 46 times in Rebirth.

1. `arg1` (int): unknown; often 2, 4, 5
2. `arg2` (int): unknown; often -1

### sprintf

`sprintf(text, format, ...)`

No. 37. Called 14 times in Rebirth.

1. `text` (address): text, filled in by the function
2. `format` (text): text with printf placeholders such as %d and %s
3. further arguments: the values for the placeholders in the text

### get_distance

`get_distance(pos1, pos2)`

No. 38. Returns `int`: distance. Called 30 times in Rebirth.

1. `pos1` (address): address of a position (x, y, z)
2. `pos2` (address): address of a position (x, y, z)

### addmove_id

`addmove_id(chara_id, x, y, z, frames)`

No. 39. Called 18 times in Rebirth.

1. `chara_id` (int): character
2. `x` (float): position on the x axis
3. `y` (float): height
4. `z` (float): position on the z axis
5. `frames` (int): duration in frames (guess); often 0, 192, 128

### set_effect_param

`set_effect_param(effect, param, value)`

No. 41. Called 90 times in Rebirth.

1. `effect` (int): effect handle
2. `param` (int): number of the setting; often 2, 9, 2053, 8, 11, 261
3. `value` (int): new value (guess); often 2, 0, 4, 1, 0x20023e, 3

### blow_object

`blow_object(arg1, pos, radius, arg4, arg5, arg6)`

No. 42. Called 14 times in Rebirth.

1. `arg1` (int): unknown; often 0
2. `pos` (address): address of a position (x, y, z)
3. `radius` (float): radius
4. `arg4` (float): unknown
5. `arg5` (float): unknown
6. `arg6` (float): unknown

### fade

`fade(frames, r, g, b, arg5, arg6, arg7)`

No. 43. Returns `void`. Called 104 times in Rebirth.

1. `frames` (int): duration in frames; often -1, 30, 60, 120
2. `r` (int): r; often 30, 0, 15, 180
3. `g` (int): g; often 30, 0, 120, 15, 50
4. `b` (int): b; often 0, 255, 192
5. `arg5` (int): unknown; often 0, 255
6. `arg6` (int): unknown; often 0, 255, 192
7. `arg7` (int): unknown; often 128, 32

### vibration

`vibration(arg1, arg2, arg3, arg4)`

No. 44. Returns `void`. Called 6 times in Rebirth.

1. `arg1` (int): unknown; often 15, 30, 60
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 15, 30, 60
4. `arg4` (float): unknown

### make_vector

`make_vector(vec, x, y, z, w)`

No. 45. Returns `void`. Called 6 times in Rebirth.

1. `vec` (address): address of a vector (x, y, z), filled in by the function
2. `x` (float): position on the x axis
3. `y` (float): height
4. `z` (float): position on the z axis
5. `w` (float): w (guess)

### blare

`blare(arg1, arg2, arg3, arg4, arg5, arg6)`

No. 46. Returns `void`. Called 2 times in Rebirth.

1. `arg1` (int): unknown; often 15
2. `arg2` (int): unknown; often 15
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown; often 2048
5. `arg5` (int): unknown; often 3
6. `arg6` (int): unknown; often 32

### sinf

`sinf(angle)`

No. 47. Returns `int`: sin. Called 3 times in Rebirth.

1. `angle` (type unknown): angle

### get_direction

`get_direction(x, z)`

No. 49. Returns `int`: direction. Called 4 times in Rebirth.

1. `x` (type unknown): position on the x axis
2. `z` (type unknown): position on the z axis

### sound

`sound(sound_id, volume, pos)`

No. 50. Called 92 times in Rebirth.

1. `sound_id` (int): sound id; often 20858, 20690, 20705, 20764, 20541, 20542
2. `volume` (int): volume; often 96, 64, 127, 48, 32
3. `pos` (int): address of a position (x, y, z)

### music

`music(music_id, volume, frames)`

No. 51. Called 10 times in Rebirth.

1. `music_id` (int): music id; often 0, 28672, 20481
2. `volume` (int): volume; often 96, 0
3. `frames` (int): duration in frames; often 0, 180, 60

### message

`message(arg1, arg2, chara_id, text, arg5)`

No. 52. Returns `int`: message window handle. Called 68 times in Rebirth.

1. `arg1` (int): unknown; often 65568, 512, 65536, 576, 0, 640
2. `arg2` (int): unknown; often 32768, -1
3. `chara_id` (int): character (guess); often 32768, 33856, 32000
4. `text` (text): text
5. `arg5` (type unknown): unknown

### set_person

`set_person(id, chara_def, x, y, z)`

No. 53. Called 64 times in Rebirth.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `chara_def` (float): name of the character definition
3. `x` (float): position on the x axis
4. `y` (float): height
5. `z` (type unknown): position on the z axis

### move_position

`move_position(chara_id, x, y, z, speed)`

No. 54. Called 104 times in Rebirth.

1. `chara_id` (int): character
2. `x` (float): position on the x axis
3. `y` (float): height
4. `z` (float): position on the z axis
5. `speed` (float): speed (guess)

### set_direction

`set_direction(chara_id, dir)`

No. 55. Called 24 times in Rebirth.

1. `chara_id` (int): character
2. `dir` (type unknown): direction

### set_camera

`set_camera(x, y, z, angle_x, angle_y, fov)`

No. 56. Returns `void`. Called 88 times in Rebirth.

1. `x` (float): position on the x axis (guess)
2. `y` (int): height (guess); often 0
3. `z` (float): position on the z axis (guess)
4. `angle_x` (type unknown): angle (guess)
5. `angle_y` (float): angle (guess); often 0
6. `fov` (float): field of view of the camera (guess)

### get_field_param_i

`get_field_param_i(arg1, arg2)`

No. 57. Called 2 times in Rebirth.

1. `arg1` (int): unknown; often 5
2. `arg2` (int): unknown; often 0

### check

`check(type, pos, [arg3], [arg4])`

No. 58. Called 20 times in Rebirth.

1. `type` (int): type; often 0, 1, 3
2. `pos` (int): address of a position (x, y, z)
3. `arg3` (int): unknown; often 0, 3; optional
4. `arg4` (address): unknown; optional

### set_game

`set_game(arg1, arg2, arg3, arg4)`

No. 60. Called 24 times in Rebirth.

1. `arg1` (int): unknown; often 0, 1, -1, 2, 3
2. `arg2` (int): unknown; often -1, 1800, 5400
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown; often 0

### set_scenario

`set_scenario(0)`

No. 61. Called 38 times in Rebirth.

1. `0` (int): 0 (guess); often 8, 0

### check_wait

`check_wait(arg1, arg2)`

No. 62. Called 4 times in Rebirth.

1. `arg1` (int): unknown; often 5
2. `arg2` (int): unknown; often 0

### enable_skip

`enable_skip(arg1, arg2)`

No. 63. Returns `void`. Called 22 times in Rebirth.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 0, 1

### strcpy

`strcpy(text1, text2)`

No. 64. Called 52 times in Rebirth.

1. `text1` (address): text, filled in by the function
2. `text2` (text): text

### set_flag

`set_flag(flag_no, value)`

No. 66. Called 62 times in Rebirth.

1. `flag_no` (int): number of the flag; often 260, 259, 258, 263, 257, 262
2. `value` (int): new value; often 1, 0

### get_flag

`get_flag(flag_no, arg2)`

No. 67. Returns `int`: flag. Called 22 times in Rebirth.

1. `flag_no` (int): number of the flag; often 262, 263, 256, 257, 260, 264
2. `arg2` (int): unknown; often 0

### set_discovery

`set_discovery(arg1)`

No. 68. Called 2 times in Rebirth.

1. `arg1` (type unknown): unknown

### get_discovery_texinfo

`get_discovery_texinfo(arg1)`

No. 69. Called 2 times in Rebirth.

1. `arg1` (int): unknown

### set_forcecube

`set_forcecube(arg1)`

No. 71. Returns `void`. Called 4 times in Rebirth.

1. `arg1` (int): unknown; often 0

### set_itemset

`set_itemset(arg1)`

No. 72. Returns `void`. Called 14 times in Rebirth.

1. `arg1` (address): unknown

### get_free_pos

`get_free_pos(pos)`

No. 74. Called 26 times in Rebirth.

1. `pos` (address): address of a position (x, y, z), filled in by the function; often 0

### get_item_count

`get_item_count(item_id)`

No. 75. Called 2 times in Rebirth.

1. `item_id` (int): item (guess); often 12

### start_gumipuyo

`start_gumipuyo(arg1, arg2, arg3, arg4, arg5, arg6)`

No. 76. Called 2 times in Rebirth.

1. `arg1` (address): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown
4. `arg4` (type unknown): unknown
5. `arg5` (type unknown): unknown
6. `arg6` (type unknown): unknown

### finish_gumipuyo

`finish_gumipuyo()`

No. 77. Called 2 times in Rebirth.

### get_mission_title

`get_mission_title(mission)`

No. 78. Returns `int`: title above the text. Called 6 times in Rebirth.

1. `mission` (address): mission

### add_score

`add_score(score_kind, chara_id)`

No. 79. Called 10 times in Rebirth.

1. `score_kind` (int): score kind
2. `chara_id` (int): character; often -100, 30

### add_count_gumipuyo

`add_count_gumipuyo(arg1, arg2)`

No. 80. Called 4 times in Rebirth.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### get_count_gumipuyo

`get_count_gumipuyo(arg1)`

No. 81. Called 4 times in Rebirth.

1. `arg1` (int): unknown; often -1, 0

### set_highscore

`set_highscore(arg1, arg2, arg3)`

No. 82. Called 2 times in Rebirth.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### get_star

`get_star()`

No. 84. Called 2 times in Rebirth.

### get_add_title_all_str

`get_add_title_all_str(arg1, arg2, arg3, arg4, arg5, arg6)`

No. 85. Called 2 times in Rebirth.

1. `arg1` (type unknown): unknown
2. `arg2` (type unknown): unknown
3. `arg3` (type unknown): unknown
4. `arg4` (type unknown): unknown
5. `arg5` (type unknown): unknown
6. `arg6` (type unknown): unknown

### add_title

`add_title(chara_id)`

No. 86. Called 2 times in Rebirth.

1. `chara_id` (type unknown): character

### check_title

`check_title(chara_id)`

No. 87. Called 2 times in Rebirth.

1. `chara_id` (type unknown): character

### vibrate_pad

`vibrate_pad(chara_id, frames, power, arg4)`

No. 88. Called 10 times in Rebirth.

1. `chara_id` (int): character; often 0
2. `frames` (int): duration in frames; often 10, 15, 20, 30
3. `power` (int): strength; often 160, 128, 96
4. `arg4` (address): unknown

### voice

`voice(voice_id, volume, pos)`

No. 89. Returns `int`: character or object (gadget) by its number. Called 9 times in Rebirth.

1. `voice_id` (int): voice id; often 0x9000005
2. `volume` (int): volume; often 127
3. `pos` (int): address of a position (x, y, z)

### get_distance_2d

`get_distance_2d(pos1, pos2)`

No. 90. Called 2 times in Rebirth.

1. `pos1` (address): address of a position (x, y, z) (guess)
2. `pos2` (int): address of a position (x, y, z) (guess)

### set_move_infield

`set_move_infield(effect, arg2, arg3)`

No. 91. Called 16 times in Rebirth.

1. `effect` (type unknown): effect handle (guess)
2. `arg2` (address): unknown
3. `arg3` (address): unknown

### env

`env()`

No. 1024. Returns `void *`: env. Called 474 times in Rebirth.

### printf

`printf(format, ...)`

No. 1 (scripts of effects). Returns `void`. Called 3 times in Rebirth.

1. `format` (text): text with printf placeholders such as %d and %s (guess)
2. further arguments: the values for the placeholders in the text

### wait

`wait(wait, value)`

No. 2 (scripts of effects). Called 1,062 times in Rebirth.

1. `wait` (int): what is waited for; one of [WAIT](#constants-of-wait)
2. `value` (int): depends on argument 1; often 1, 30, 60, 120, 10, 240

### start_effect

`start_effect(effect, arg2)`

No. 3 (scripts of effects). Called 19 times in Rebirth.

1. `effect` (address): effect handle
2. `arg2` (int): unknown; often 0

### rand_ranges

`rand_ranges(min1, max1, min2, max2)`

No. 4 (scripts of effects). Returns `int`: random part. Called 45 times in Rebirth.

1. `min1` (int): lowest value; often -16, -160, 128, -320, -640, 64
2. `max1` (int): highest value; often -4, 160, -20, 320, 640, 256
3. `min2` (int): lowest value; often 0, 4, 10, 20
4. `max2` (int): highest value; often 0, 16, 100, 40, 50, 80

## Other functions

No script calls these.

| No. | Call | |
|---|---|---|
| 4 | `destroy_id(id)` |  |
| 9 | `create_texture()` |  |
| 13 | `get_palette()` |  |
| 14 | `set_palette()` |  |
| 15 | `set_chara_palette()` |  |
| 40 | `get_effect_id()` |  |
| 48 | `cosf(angle)` | returns `int`: cos |
| 59 | `exec_remote()` |  |
| 65 | `font2sjis()` |  |
| 70 | `register_callback()` |  |
| 73 | `reset_field()` |  |
| 83 | `get_highscore()` |  |
| 92 | `print_debug(format, ...)` |  |
| 93 | `tomoicheck()` |  |
| 5 (scripts of effects) | `exec_effect(script)` | returns `int`: thread handle |
| 6 (scripts of effects) | `is_effect(effect)` |  |

## Constants

Longer lists are in `hosts/xillia_constants.txt`.

### Constants of CHARA

`CID_TOP` = 1, `CID_JUR` = 2, `CID_MIR` = 3, `CID_ALV` = 4, `CID_ELI` = 5, `CID_LOE` = 6, `CID_REI` = 7, `CID_GAI` = 8, `CID_MUS` = 9, `CID_TIP` = 10, `CID_NAH` = 11, `CID_JIL` = 12, `CID_WNG` = 13, `CID_AGU` = 14, `CID_PLZ` = 15, `CID_JAO` = 16, `CID_IVA` = 17, `CID_D01` = 18, `CID_MXW` = 19, `CID_EDE` = 20, `CID_CRA` = 21, `CID_DRO` = 22, `CID_HOU` = 23, `CID_FAT` = 24, `CID_MOT` = 25, `CID_WAR` = 26, `CID_SON` = 27, `CID_LET` = 28, `CID_D02` = 29, `CID_ISL` = 30, `CID_D03` = 31, `CID_YGS` = 32, `CID_D04` = 33, `CID_D05` = 34, `CID_D06` = 35, `CID_D07` = 36, `CID_IFU` = 37, `CID_SYL` = 38, `CID_WON` = 39, `CID_NOM` = 40 and 299 more

### Constants of WAIT

`WAIT_CLOCK` = 1, `WAIT_ID` = 2
