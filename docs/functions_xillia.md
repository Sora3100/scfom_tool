# Functions of the scripts: Tales of Xillia and Xillia 2

Made by `tools/function_docs.py`; change `hosts/signatures.txt` or `hosts/arguments.txt` instead of this file.

- **(guess)**: the name is only concluded from what the scripts pass. Without it, it comes from the game's code
  or from what the function is known to do.
- **[argument]**, **optional**: some calls leave it out.
- **often**: the most common numbers in the scripts. **unknown**: nothing points to a meaning.
- **address**: the script passes `&variable` or an array.

The scripts use 1241 of the functions, with 2198 arguments: 1343 known, 159 guessed, 696 unknown.

Names of arguments come from the PC version of Xillia where possible. "Does nothing in the PC version" means its
code is empty there; on the PS3 it can still do something.

Contents: [used functions](#used-functions), [other functions](#other-functions), [constants](#constants)

## Used functions

### print_debug

`print_debug(format, ...)`

No. 1. Called once in Xillia, 2 times in Xillia 2.

1. `format` (text): text with printf placeholders such as %d and %s (guess)
2. further arguments: the values for the placeholders in the text

### set_person

`set_person(id, chara_def, x, y, z, dir)`

No. 2. Called 1,698 times in Xillia, 1,265 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `chara_def` (text): name of the character definition
3. `x` (int): position on the x axis; often 0, -100, -2390, -50, 3148, 50
4. `y` (int): height; often 1000, 0, 12500, 302
5. `z` (int): position on the z axis; often 0, -3000, -500, 400, -1, 878
6. `dir` (int): direction; often 0, 180, 45, 90

### set_param

`set_param(id, param, [value])`

No. 3. Called 6,129 times in Xillia, 3,649 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `param` (int): number of the setting; one of [CHARA_PARAM](#constants-of-chara_param)
3. `value` (int): new value; often 0, 1; optional

### suspend

`suspend(wait, frames)`

No. 4. Called 93,141 times in Xillia, 60,909 times in Xillia 2.

1. `wait` (int): what is waited for; one of [SUSPEND](#constants-of-suspend)
2. `frames` (int): duration in frames; often 1, 0, 30, 2, 60, 50

### move_dir

`move_dir(id, yaw, speed)`

No. 5. Called 32 times in Xillia, 72 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `yaw` (int): direction
3. `speed` (int): speed (guess); often -1, 30, 360, 720

### move_pos

`move_pos(id, x, y, z, frames)`

No. 6. Called 592 times in Xillia, 1,627 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `x` (int): position on the x axis; often -4, 13, -3, 12, -100, -113
3. `y` (int): height; often 1099, 1115, 1327, 1343, 0, 60
4. `z` (int): position on the z axis; often -358, 107, 0, -347, 114, -3800
5. `frames` (float): duration in frames

### get_pos

`get_pos(id, pos)`

No. 7. Called 7,273 times in Xillia, 3,741 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `pos` (address of `Vec3`): position (x, y, z), filled in by the function

### get_global

`get_global()`

No. 8. Returns `int`: global. Called 7,770 times in Xillia, 4,609 times in Xillia 2.

### strlen

`strlen(text)`

No. 9. Returns `int`: length. Called 954 times in Xillia, 32,755 times in Xillia 2.

1. `text` (text): text

### strcpy

`strcpy(text1, text2)`

No. 10. Called 4,747 times in Xillia, 5,039 times in Xillia 2.

1. `text1` (address): text, filled in by the function
2. `text2` (text): text

### strncpy

`strncpy(text1, text2, length)`

No. 11. Called 320 times in Xillia, 1,878 times in Xillia 2.

1. `text1` (address): text, filled in by the function
2. `text2` (text): text
3. `length` (int): length; often 3, 64, 48, 9, 16

### strcmp

`strcmp(text1, text2)`

No. 12. Called 20,115 times in Xillia, 27,842 times in Xillia 2.

1. `text1` (text): text
2. `text2` (text): text

### strncmp

`strncmp(text1, text2, length)`

No. 13. Called 20 times in Xillia, 14 times in Xillia 2.

1. `text1` (text): text
2. `text2` (text): text
3. `length` (int): length; often 3, 4

### stricmp

`stricmp(text1, text2)`

No. 14. Called once in Xillia, once in Xillia 2.

1. `text1` (text): text
2. `text2` (text): text

### strcat

`strcat(text1, text2)`

No. 16. Called 370 times in Xillia, 12,373 times in Xillia 2.

1. `text1` (address): text, filled in by the function
2. `text2` (text): text

### strncat

`strncat(text1, text2, length)`

No. 17. Called 2 times in Xillia, 2 times in Xillia 2.

1. `text1` (address): text, filled in by the function
2. `text2` (text): text
3. `length` (int): length; often 128

### strstr

`strstr(text1, text2)`

No. 18. Returns `int`: 1 if found. Called 31 times in Xillia, 39 times in Xillia 2.

1. `text1` (text): text
2. `text2` (text): text

### btl_set_param_i

`btl_set_param_i(unit, param, value)`

No. 19. Called 19,564 times in Xillia, 22,879 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [PARAM](#constants-of-param)
3. `value` (int): depends on argument 2; one of [MOTION](#constants-of-motion)

### btl_set_param_f

`btl_set_param_f(unit, param, value)`

No. 20. Called 17,098 times in Xillia, 21,193 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [PARAM](#constants-of-param)
3. `value` (float): depends on argument 2

### btl_set_param_p

`btl_set_param_p(unit, param, value)`

No. 21. Called 3,668 times in Xillia, 4,553 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [PARAM](#constants-of-param)
3. `value` (text): depends on argument 2

### btl_get_param_i

`btl_get_param_i(unit, param)`

No. 22. Returns `int`: depends on argument 2. Called 55,162 times in Xillia, 89,020 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [PARAM](#constants-of-param)

### btl_get_param_f

`btl_get_param_f(unit, param)`

No. 23. Returns `float`: depends on argument 2. Called 27,614 times in Xillia, 28,350 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [PARAM](#constants-of-param)

### btl_get_param_p

`btl_get_param_p(unit, param)`

No. 24. Returns `void *`: depends on argument 2. Called 1,898 times in Xillia, 1,958 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [PARAM](#constants-of-param)

### move_pos_spline

`move_pos_spline(id, points, point_count, frames, arg5, [arg6])`

No. 25. Called 2,178 times in Xillia, 128 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `points` (address): address of a list of positions
3. `point_count` (int): number of positions; often 1, 2, 4
4. `frames` (float): duration in frames
5. `arg5` (float): unknown
6. `arg6` (float): unknown; optional

### set_traction

`set_traction(id, model_name, x, y, z, dir)`

No. 26. Called 76 times in Xillia, 40 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `model_name` (text): name of the model
3. `x` (int): position on the x axis; often -500, -700, -850, 1400
4. `y` (int): height; often 0, 150, 300
5. `z` (int): position on the z axis; often 450, -300, 150, 600, 0, 300
6. `dir` (int): direction; often 0, 45

### btl_set_at

`btl_set_at(unit, at_label, enable, attack_id, attack_status, damage_rate)`

No. 27. Called 2,568 times in Xillia, 2,056 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `at_label` (int): label of the attack collision (guess); often 1, 6, 4
3. `enable` (int): 1 on, 0 off; often 1, 0
4. `attack_id` (int): number of the attack; often 0, 1, 2, 3
5. `attack_status` (int): number of the attack's data; often 0, 1882, 760, 991, 521
6. `damage_rate` (float): factor for the damage (guess)

### rand

`rand(max)`

No. 29. Returns `int`: random part. Called 5,307 times in Xillia, 4,916 times in Xillia 2.

1. `max` (int): highest value; often 100, 3, 10, 2, 101, 6

### sqrtf

`sqrtf(value)`

No. 30. Returns `float`: root. Called 1,532 times in Xillia, 544 times in Xillia 2.

1. `value` (float): new value (guess)

### abs

`abs(random)`

No. 31. Called 4 times in Xillia 2.

1. `random` (int): random part (guess)

### fabs

`fabs(value)`

No. 32. Returns `float`: absolute instead of relative. Called 1,396 times in Xillia, 1,514 times in Xillia 2.

1. `value` (float): new value (guess)

### sinf

`sinf(angle)`

No. 33. Returns `float`: sin. Called 1,624 times in Xillia, 486 times in Xillia 2.

1. `angle` (float): angle

### cosf

`cosf(angle)`

No. 34. Returns `float`: cos. Called 1,062 times in Xillia, 267 times in Xillia 2.

1. `angle` (float): angle

### tanf

`tanf(angle)`

No. 35. Returns `float`: tan. Called 5 times in Xillia 2.

1. `angle` (float): angle

### atan2f

`atan2f(x, z)`

No. 36. Returns `float`: angle. Called 682 times in Xillia, 370 times in Xillia 2.

1. `x` (float): position on the x axis
2. `z` (float): position on the z axis

### mtx_inverse

`mtx_inverse(mtx, id)`

No. 37. Called 9 times in Xillia, 6 times in Xillia 2.

1. `mtx` (address): address of a 4x4 matrix (guess)
2. `id` (address): character or object (gadget) by its number

### mtx_rotation_x

`mtx_rotation_x(mtx, angle)`

No. 39. Called 823 times in Xillia, 342 times in Xillia 2.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `angle` (float): angle

### mtx_rotation_y

`mtx_rotation_y(mtx, angle)`

No. 40. Called 895 times in Xillia, 366 times in Xillia 2.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `angle` (float): angle

### mtx_rotation_z

`mtx_rotation_z(mtx, angle)`

No. 41. Called 67 times in Xillia, 90 times in Xillia 2.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `angle` (float): angle

### mtx_scaling

`mtx_scaling(mtx, x, y, z)`

No. 42. Called 58 times in Xillia, 12 times in Xillia 2.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `x` (type unknown): position on the x axis
3. `y` (type unknown): height
4. `z` (type unknown): position on the z axis

### mtx_translation

`mtx_translation(mtx, x, y, z)`

No. 43. Called 139 times in Xillia, 105 times in Xillia 2.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `x` (float): position on the x axis
3. `y` (float): height
4. `z` (float): position on the z axis

### mtx_multiply

`mtx_multiply(mtx1, mtx2, mtx3)`

No. 44. Called 1,944 times in Xillia, 956 times in Xillia 2.

1. `mtx1` (address of `Matrix`): 4x4 matrix, filled in by the function
2. `mtx2` (address of `Matrix`): 4x4 matrix
3. `mtx3` (address of `Matrix`): 4x4 matrix

### mtx_identity

`mtx_identity(mtx)`

No. 45. Called 1,842 times in Xillia, 663 times in Xillia 2.

1. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function

### vec_normalize

`vec_normalize(dir1, dir2)`

No. 46. Returns `int`: length. Called 1,755 times in Xillia, 418 times in Xillia 2.

1. `dir1` (address of `Vec3`): direction, filled in by the function
2. `dir2` (address of `Vec3`): direction

### vec_add

`vec_add(vec1, vec2, vec3)`

No. 47. Called 2,582 times in Xillia, 1,694 times in Xillia 2.

1. `vec1` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `vec2` (address of `Vec3`): vector (x, y, z)
3. `vec3` (address of `Vec3`): vector (x, y, z)

### vec_subtract

`vec_subtract(diff, vec1, vec2)`

No. 48. Called 2,840 times in Xillia, 987 times in Xillia 2.

1. `diff` (address of `Vec3`): diff, filled in by the function
2. `vec1` (address of `Vec3`): vector (x, y, z)
3. `vec2` (address of `Vec3`): vector (x, y, z)

### vec_scale

`vec_scale(vec1, vec2, scale)`

No. 49. Called 929 times in Xillia, 1,035 times in Xillia 2.

1. `vec1` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `vec2` (address of `Vec3`): vector (x, y, z)
3. `scale` (float): address of a size (x, y, z)

### vec_cross

`vec_cross(normal, vec1, vec2)`

No. 50. Called 64 times in Xillia, 42 times in Xillia 2.

1. `normal` (address of `Vec3`): normal, filled in by the function
2. `vec1` (address of `Vec3`): vector (x, y, z)
3. `vec2` (address of `Vec3`): vector (x, y, z)

### vec_dot

`vec_dot(vec1, vec2)`

No. 51. Returns `float`: dot. Called 126 times in Xillia, 89 times in Xillia 2.

1. `vec1` (address of `Vec3`): vector (x, y, z)
2. `vec2` (address of `Vec3`): vector (x, y, z)

### vec_length

`vec_length(vec)`

No. 52. Returns `float`: length. Called 765 times in Xillia, 212 times in Xillia 2.

1. `vec` (address of `Vec3`): vector (x, y, z)

### vec_length_sq

`vec_length_sq(vec)`

No. 53. Returns `float`: length sq. Called 44 times in Xillia, 20 times in Xillia 2.

1. `vec` (address of `Vec3`): vector (x, y, z)

### vec_transform_v3

`vec_transform_v3(vec1, vec2, mtx)`

No. 54. Called 1,359 times in Xillia, 444 times in Xillia 2.

1. `vec1` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `vec2` (address of `Vec3`): vector (x, y, z)
3. `mtx` (address of `Matrix`): 4x4 matrix

### btl_get_script_id

`btl_get_script_id()`

No. 55. Returns `int`: script id. Called 850 times in Xillia, 1,652 times in Xillia 2.

### btl_get_bone_pos

`btl_get_bone_pos(unit, pos, transform, abs)`

No. 56. Called 14 times in Xillia, 29 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `pos` (address): address of a position (x, y, z), filled in by the function
3. `transform` (int): bone or part of the model; one of [TRANSFORM](#constants-of-transform)
4. `abs` (int): absolute instead of relative (1 yes, 0 no); often 1, 0

### btl_get_bone_matrix

`btl_get_bone_matrix(unit, mtx, transform, abs)`

No. 57. Called 4 times in Xillia, 9 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `mtx` (address): address of a 4x4 matrix, filled in by the function
3. `transform` (int): bone or part of the model; one of [TRANSFORM](#constants-of-transform)
4. `abs` (int): absolute instead of relative (1 yes, 0 no); often 1

### btl_set_brake_default

`btl_set_brake_default(unit)`

No. 58. Called 2 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_set_gravity_default

`btl_set_gravity_default(unit)`

No. 59. Called 2 times in Xillia, 2 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### printf

`printf(format, ...)`

No. 60. Does nothing in the PC version. Called 55,781 times in Xillia, 113,596 times in Xillia 2.

1. `format` (text): text with printf placeholders such as %d and %s (guess)
2. further arguments: the values for the placeholders in the text

### sprintf

`sprintf(text, format, ...)`

No. 61. Called 3,928 times in Xillia, 34,719 times in Xillia 2.

1. `text` (address): text, filled in by the function
2. `format` (text): text with printf placeholders such as %d and %s
3. further arguments: the values for the placeholders in the text

### btl_is_unit

`btl_is_unit(unit)`

No. 62. Called 13,062 times in Xillia, 14,029 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### change_map

`change_map(map_name, x, y, z, dir)`

No. 63. Called 186 times in Xillia, 443 times in Xillia 2.

1. `map_name` (text): map name
2. `x` (int): position on the x axis; often 0, 2925, 10, 5388, 1799, -921
3. `y` (int): height; often 0, 302, -489, 190, 4, 5
4. `z` (int): position on the z axis; often 0, 10, -3449, -1600, -382, -57
5. `dir` (int): direction; often 0, -90, 90, 158, -177, -180

### start_demo

`start_demo()`

No. 64. Called 3,248 times in Xillia, 2,512 times in Xillia 2.

### finish_demo

`finish_demo()`

No. 65. Called 3,266 times in Xillia, 1,916 times in Xillia 2.

### fadeout

`fadeout(frames, color)`

No. 66. Called 1,696 times in Xillia, 1,773 times in Xillia 2.

1. `frames` (float): duration in frames
2. `color` (int): address of a color (r, g, b, a)

### fadein

`fadein(frames)`

No. 67. Called 1,636 times in Xillia, 2,084 times in Xillia 2.

1. `frames` (float): duration in frames

### btl_set_cancel_point

`btl_set_cancel_point(unit, cancel_kind, start_frame, end_frame)`

No. 68. Called 5,652 times in Xillia, 6,331 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `cancel_kind` (int): cancel kind; one of [CANCEL_POINT](#constants-of-cancel_point)
3. `start_frame` (float): start frame
4. `end_frame` (float): end frame

### btl_set_mo

`btl_set_mo(unit, mo_label, disable1, disable2)`

No. 69. Called 146 times in Xillia, 202 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [CHARA](#constants-of-chara)
2. `mo_label` (int): label of the body collision (guess); often 5, 4, 3
3. `disable1` (int): 1 disabled, 0 enabled; often 0, 1
4. `disable2` (int): 1 disabled, 0 enabled; often 0, 1

### get_free_id

`get_free_id()`

No. 70. Returns `int`: character or object (gadget) by its number. Called 1,034 times in Xillia, 4,293 times in Xillia 2.

### set_pos

`set_pos(id, pos)`

No. 71. Called 9,988 times in Xillia, 9,191 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `pos` (address of `Vec3`): position (x, y, z)

### get_dir

`get_dir(id)`

No. 72. Returns `int`: direction. Called 2,496 times in Xillia, 2,144 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_dir

`set_dir(id, dir)`

No. 73. Called 2,510 times in Xillia, 2,942 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `dir` (int): direction; often 0, 180, -150, -43, -68, -98

### get_rotate

`get_rotate(id, rot)`

No. 74. Called 363 times in Xillia, 230 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `rot` (address of `Vec3`): rotation (x, y, z), filled in by the function

### set_rotate

`set_rotate(id, rot)`

No. 75. Called 3,134 times in Xillia, 3,253 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `rot` (address of `Vec3`): rotation (x, y, z)

### get_scale

`get_scale(id, scale)`

No. 76. Called 279 times in Xillia, 682 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `scale` (address of `Vec3`): size (x, y, z), filled in by the function

### set_scale

`set_scale(id, scale)`

No. 77. Called 856 times in Xillia, 883 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `scale` (address of `Vec3`): size (x, y, z)

### delete_person

`delete_person(id)`

No. 78. Called 784 times in Xillia, 674 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### delete_gadget

`delete_gadget(id)`

No. 79. Called 790 times in Xillia, 1,771 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_gadget

`set_gadget(id, model_name, x, y, z, dir)`

No. 80. Called 2,048 times in Xillia, 2,984 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `model_name` (text): name of the model
3. `x` (int): position on the x axis; often 0, 4086, 4162, 50
4. `y` (int): height; often 0, 1000, 150, 420, 246, 3
5. `z` (int): position on the z axis; often 0, -2700, -4000, 2180, 40, 4000
6. `dir` (int): direction; often 0, 40, 90

### get_gadget_flag

`get_gadget_flag(id, flag)`

No. 81. Returns `int`: flag. Called 2,260 times in Xillia, 5,760 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `flag` (int): flag; one of [GADGET_FLAG](#constants-of-gadget_flag)

### set_gadget_flag

`set_gadget_flag(id, flag, enable)`

No. 82. Called 36,200 times in Xillia, 31,925 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `flag` (int): flag; one of [GADGET_FLAG](#constants-of-gadget_flag)
3. `enable` (int): 1 on, 0 off; often 0, 1

### get_fps

`get_fps()`

No. 83. Returns `int`: fps. Called 150 times in Xillia, 90 times in Xillia 2.

### get_framerate

`get_framerate()`

No. 84. Returns `float`: frame time. Called 5,902 times in Xillia, 3,344 times in Xillia 2.

### get_gadget_userbuffer

`get_gadget_userbuffer(id, arg2)`

No. 85. Returns `void *`: user buffer. Called 4,834 times in Xillia, 3,951 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0

### set_gadget_userbuffer

`set_gadget_userbuffer(id, arg2, size)`

No. 86. Called 1,274 times in Xillia, 933 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0
3. `size` (int): size in bytes; often 232, 228

### set_variable_window

`set_variable_window(arg1, arg2, arg3, arg4, arg5, arg6)`

No. 87. Does nothing in the PC version. Called 4 times in Xillia, 4 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (text): unknown
3. `arg3` (text): unknown
4. `arg4` (text): unknown
5. `arg5` (float): unknown
6. `arg6` (float): unknown

### get_param

`get_param(id, param)`

No. 88. Returns `int`: new value. Called 748 times in Xillia, 322 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `param` (int): number of the setting; one of [CHARA_PARAM](#constants-of-chara_param)

### btl_effect_create_from_id

`btl_effect_create_from_id(owner, effect_id)`

No. 90. Returns `int`: effect handle. Called 8,892 times in Xillia, 10,031 times in Xillia 2.

1. `owner` (int): unit the effect belongs to; one of [SELF](#constants-of-self)
2. `effect_id` (int): number of the effect; one of [EFFECT_LABEL](#constants-of-effect_label)

### btl_effect_is_ready

`btl_effect_is_ready(effect)`

No. 91. Called 504 times in Xillia, 494 times in Xillia 2.

1. `effect` (int): effect handle

### btl_effect_boot

`btl_effect_boot(effect)`

No. 92. Called 11,616 times in Xillia, 11,325 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)

### btl_effect_create_from_name

`btl_effect_create_from_name(owner, effect_name)`

No. 93. Returns `int`: effect handle. Called 1,264 times in Xillia, 928 times in Xillia 2.

1. `owner` (int): unit the effect belongs to; one of [SELF](#constants-of-self)
2. `effect_name` (text): name of the effect

### get_color

`get_color(id, color)`

No. 94. Called 1,328 times in Xillia, 1,514 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `color` (address of `Color`): color (r, g, b, a), filled in by the function

### set_color

`set_color(id, color)`

No. 95. Called 1,636 times in Xillia, 2,670 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `color` (address of `Color`): color (r, g, b, a)

### btl_effect_set_param

`btl_effect_set_param(effect, param, value)`

No. 96. Called 28,636 times in Xillia, 27,487 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [EFFECT_PARAM](#constants-of-effect_param)
3. `value` (address): depends on argument 2; often 0

### is_default_costume

`is_default_costume(id)`

No. 97. Called 1,278 times in Xillia, 466 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### unused_100

`unused_100()`

No. 100. Called 2 times in Xillia, 2 times in Xillia 2.

### create_thread

`create_thread(callback, ...)`

No. 101. Returns `int`: thread handle. Called 15,503 times in Xillia, 28,698 times in Xillia 2.

1. `callback` (int): function that is started as a thread or called later
2. further arguments: given to the started function

### get_gadget_parent

`get_gadget_parent(id)`

No. 103. Returns `int`: character or object it is attached to. Called 16 times in Xillia, 5 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### btl_effect_delete

`btl_effect_delete(effect)`

No. 106. Called 4,126 times in Xillia, 4,152 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)

### btl_effect_set_loop_point

`btl_effect_set_loop_point(effect, loop_start, loop_end)`

No. 110. Called 182 times in Xillia, 143 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)
2. `loop_start` (float): loop start
3. `loop_end` (float): loop end

### clear_motion

`clear_motion(id, channel)`

No. 111. Called 3,716 times in Xillia, 1,708 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `channel` (int): channel; one of [MOTION_CHANNEL](#constants-of-motion_channel)

### set_motion

`set_motion(id, motion_name, lerp_frames)`

No. 112. Called 12,177 times in Xillia, 7,433 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `motion_name` (text): name of the motion
3. `lerp_frames` (float): frames for blending from the last motion

### set_lookat

`set_lookat(id, target_id, transform, offset, frames)`

No. 113. Called 1,392 times in Xillia, 607 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `target_id` (int): character or object that is the target; one of [CHARA](#constants-of-chara)
3. `transform` (int): bone or part of the model; one of [TRANSFORM](#constants-of-transform)
4. `offset` (address): address of a shift (x, y, z); often 0
5. `frames` (float): duration in frames

### reset_lookat

`reset_lookat(id, frames)`

No. 114. Called 3,008 times in Xillia, 1,054 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `frames` (float): duration in frames

### get_gadget_id_from_name

`get_gadget_id_from_name(gadget_name)`

No. 115. Returns `int`: gadget id, one of [CHARA](#constants-of-chara). Called 1,874 times in Xillia, 1,100 times in Xillia 2.

1. `gadget_name` (text): name of the object

### get_calc_color

`get_calc_color(id, color)`

No. 116. Called 10 times in Xillia, 6 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `color` (address): address of a color (r, g, b, a) (guess)

### get_view_matrix

`get_view_matrix(arg1)`

No. 117. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown

### unused_121

`unused_121(arg1, arg2, arg3)`

No. 121. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### unused_123

`unused_123(arg1, arg2, arg3)`

No. 123. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### unused_124

`unused_124(arg1, arg2, arg3)`

No. 124. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### unused_125

`unused_125(arg1, arg2)`

No. 125. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (address): unknown

### unused_127

`unused_127(arg1, arg2)`

No. 127. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (address): unknown

### unused_128

`unused_128(arg1, arg2)`

No. 128. Called once in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (address): unknown

### set_fps

`set_fps(arg1)`

No. 130. Called 12 times in Xillia, 9 times in Xillia 2.

1. `arg1` (int): unknown; often 60

### gamepad_is_on

`gamepad_is_on(pad, button)`

No. 131. Called 138 times in Xillia, 1,270 times in Xillia 2.

1. `pad` (int): controller; often 0
2. `button` (int): button; one of [BUTTON](#constants-of-button)

### gamepad_is_press

`gamepad_is_press(pad, button)`

No. 132. Called 318 times in Xillia, 421 times in Xillia 2.

1. `pad` (int): controller; often 0, 1
2. `button` (int): button; one of [BUTTON](#constants-of-button)

### gamepad_is_repeat

`gamepad_is_repeat(pad, button)`

No. 134. Called 19 times in Xillia, 19 times in Xillia 2.

1. `pad` (int): controller; often 0
2. `button` (int): button; one of [BUTTON](#constants-of-button)

### attach_file

`attach_file(id, file_name)`

No. 135. Called 5,525 times in Xillia, 3,062 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `file_name` (text): name of the file

### update_thread

`update_thread(thread)`

No. 136. Called 2,420 times in Xillia, 24,433 times in Xillia 2.

1. `thread` (int): thread handle

### is_thread

`is_thread(thread)`

No. 137. Called 7,626 times in Xillia, 3,989 times in Xillia 2.

1. `thread` (int): thread handle

### get_glow_color

`get_glow_color(id, glow_color)`

No. 138. Called 402 times in Xillia, 707 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `glow_color` (address of `Color`): color (r, g, b, a), filled in by the function

### set_glow_color

`set_glow_color(id, glow_color)`

No. 139. Called 512 times in Xillia, 825 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `glow_color` (address of `Color`): color (r, g, b, a)

### get_chara_def

`get_chara_def(id)`

No. 140. Returns `u32 *`: name of the character definition. Called 17 times in Xillia, 9 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### get_gadget_name_from_id

`get_gadget_name_from_id(id)`

No. 143. Returns `int`: name of the object. Called 48 times in Xillia, 34 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### replace_texture

`replace_texture(id, material_name, texture_name)`

No. 146. Does nothing in the PC version. Called 60 times in Xillia, 82 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `material_name` (text): material name
3. `texture_name` (text): texture name

### set_fixed_chara_light

`set_fixed_chara_light(id)`

No. 147. Called 1,984 times in Xillia, 340 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### exit

`exit(code)`

No. 148. Called 3,034 times in Xillia, 1,221 times in Xillia 2.

1. `code` (int): result of the script (guess); often 0, 1

### boot_inn_event

`boot_inn_event()`

No. 149. Called 14 times in Xillia, 10 times in Xillia 2.

### get_fixed_chara_light

`get_fixed_chara_light(id)`

No. 150. Called 990 times in Xillia, 169 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_scope

`set_scope(scope_name, points, point_count)`

No. 153. Called 58 times in Xillia, 64 times in Xillia 2.

1. `scope_name` (text): name of the trigger area
2. `points` (address): address of a list of positions
3. `point_count` (int): number of positions; often 4, 2, 6

### event

`event(event_name)`

No. 154. Called 81 times in Xillia, 11 times in Xillia 2.

1. `event_name` (text): event name

### get_camera_from

`get_camera_from()`

No. 155. Returns `int`: camera from. Called 5,978 times in Xillia, 3,075 times in Xillia 2.

### get_camera_at

`get_camera_at()`

No. 156. Returns `int`: camera at. Called 6,030 times in Xillia, 3,086 times in Xillia 2.

### get_camera_up

`get_camera_up()`

No. 157. Returns `int`: camera up. Called 2,744 times in Xillia, 754 times in Xillia 2.

### get_camera_fov

`get_camera_fov()`

No. 158. Returns `float`: field of view of the camera. Called 200 times in Xillia, 137 times in Xillia 2.

### set_camera_fov

`set_camera_fov(fov)`

No. 159. Called 9,581 times in Xillia, 1,593 times in Xillia 2.

1. `fov` (float): field of view of the camera

### get_gadget_time

`get_gadget_time(id, arg2)`

No. 160. Returns `float`: gadget time. Called 4 times in Xillia, 2 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0

### get_gadget_totaltime

`get_gadget_totaltime(id)`

No. 161. Returns `float`: gadget totaltime. Called 2 times in Xillia.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### get_gadget_motion_time

`get_gadget_motion_time(id, arg2)`

No. 162. Returns `float`: time in the motion. Called 1,170 times in Xillia, 260 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0

### get_gadget_motion_totaltime

`get_gadget_motion_totaltime(id)`

No. 163. Returns `float`: motion length. Called 1,326 times in Xillia, 424 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### get_gadget_parts_time

`get_gadget_parts_time(id, arg2)`

No. 164. Returns `float`: parts time. Called 12 times in Xillia, 3 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0, 1

### get_gadget_parts_totaltime

`get_gadget_parts_totaltime(id)`

No. 165. Returns `float`: parts totaltime. Called 24 times in Xillia, 10 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### get_slash_def

`get_slash_def(id, 0, arg3, arg4, arg5, arg6)`

No. 166. Called 4 times in Xillia, 2 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `0` (int): 0 (guess)
3. `arg3` (int): unknown
4. `arg4` (int): unknown
5. `arg5` (int): unknown
6. `arg6` (int): unknown

### set_visibility

`set_visibility(id, transform, enable)`

No. 167. Called 26 times in Xillia, 64 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `transform` (int): bone or part of the model; one of [TRANSFORM](#constants-of-transform)
3. `enable` (int): 1 on, 0 off; often 0, 1

### set_attachment_color

`set_attachment_color(id, attachment_name, color)`

No. 168. Called 12 times in Xillia, 10 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name
3. `color` (address): address of a color (r, g, b, a)

### get_attachment_color

`get_attachment_color(id, attachment_name, color)`

No. 169. Called 8 times in Xillia, 6 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name
3. `color` (address): address of a color (r, g, b, a), filled in by the function

### set_wind

`set_wind(dir, power, flutter, cycle, random)`

No. 170. Called 186 times in Xillia, 21 times in Xillia 2.

1. `dir` (address of `Vec3`): direction; often 0
2. `power` (float): strength
3. `flutter` (float): how much it flutters
4. `cycle` (float): length of a cycle
5. `random` (float): random part

### set_wind_private

`set_wind_private(id, dir, power, flutter, cycle, random)`

No. 171. Called 182 times in Xillia, 19 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `dir` (address): direction (guess)
3. `power` (float): strength
4. `flutter` (float): how much it flutters
5. `cycle` (float): length of a cycle
6. `random` (float): random part

### get_stream_time

`get_stream_time()`

No. 172. Returns `float`: stream time. Called 1,700 times in Xillia, 468 times in Xillia 2.

### set_stream

`set_stream(event_name)`

No. 173. Called 1,416 times in Xillia, 466 times in Xillia 2.

1. `event_name` (text): event name

### set_matrix

`set_matrix(id, mtx)`

No. 174. Called 18 times in Xillia, 14 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `mtx` (address of `Matrix`): 4x4 matrix

### btl_effect_get_mtx_billboard_xy

`btl_effect_get_mtx_billboard_xy(mtx, rot)`

No. 175. Called 18 times in Xillia, 10 times in Xillia 2.

1. `mtx` (address): address of a 4x4 matrix (guess)
2. `rot` (address): address of a rotation (x, y, z) (guess)

### is_gadget

`is_gadget(id, [arg2])`

No. 176. Returns `int`: exists. Called 22,053 times in Xillia, 18,625 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; optional

### destroy_thread

`destroy_thread(thread)`

No. 177. Called 14,627 times in Xillia, 5,881 times in Xillia 2.

1. `thread` (int): thread handle

### set_camera_motion

`set_camera_motion(motion_name, offset)`

No. 178. Called 140 times in Xillia, 1,046 times in Xillia 2.

1. `motion_name` (int): name of the motion; often 0
2. `offset` (float): address of a shift (x, y, z)

### btl_get_state

`btl_get_state()`

No. 181. Returns `int`: battle state, one of [BATTLE_STATE](#constants-of-battle_state). Called 94 times in Xillia, 28 times in Xillia 2.

### btl_begin_event

`btl_begin_event()`

No. 182. Called 48 times in Xillia, 15 times in Xillia 2.

### btl_end_event

`btl_end_event()`

No. 183. Called 62 times in Xillia, 13 times in Xillia 2.

### btl_get_nb_unit

`btl_get_nb_unit(kind)`

No. 184. Returns `int`: unit count. Called 432 times in Xillia, 744 times in Xillia 2.

1. `kind` (int): kind; one of [KIND](#constants-of-kind)

### btl_get_unit

`btl_get_unit(kind, index)`

No. 185. Returns `int`: unit in the battle. Called 356 times in Xillia, 680 times in Xillia 2.

1. `kind` (int): kind; one of [KIND](#constants-of-kind)
2. `index` (int): index

### btl_get_nb_live_unit

`btl_get_nb_live_unit(kind)`

No. 186. Returns `int`: unit count. Called 358 times in Xillia, 441 times in Xillia 2.

1. `kind` (int): kind; one of [KIND](#constants-of-kind)

### btl_get_live_unit

`btl_get_live_unit(kind, index)`

No. 187. Returns `int`: unit in the battle. Called 338 times in Xillia, 434 times in Xillia 2.

1. `kind` (int): kind; one of [KIND](#constants-of-kind)
2. `index` (int): index; often 0

### set_event_cut_parameter

`set_event_cut_parameter(cut_no, start_frame, end_frame, cut_frame, [arg5])`

No. 188. Called 2,750 times in Xillia, 1,122 times in Xillia 2.

1. `cut_no` (int): cut no; often 0
2. `start_frame` (int): start frame; often 0
3. `end_frame` (int): end frame; often 0
4. `cut_frame` (int): cut frame; often 0
5. `arg5` (int): unknown; often 0; optional

### btl_have_motion

`btl_have_motion(unit, motion)`

No. 189. Called 304 times in Xillia, 236 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `motion` (int): motion; one of [MOTION](#constants-of-motion)

### btl_ai_select_target

`btl_ai_select_target(unit)`

No. 190. Called 78 times in Xillia, 61 times in Xillia 2.

1. `unit` (int): unit in the battle (guess); one of [CHARA](#constants-of-chara)

### set_affect_highlight_map

`set_affect_highlight_map()`

No. 191. Called 2 times in Xillia, once in Xillia 2.

### rand_range

`rand_range(min, max)`

No. 192. Returns `float`: random part. Called 720 times in Xillia, 580 times in Xillia 2.

1. `min` (float): lowest value
2. `max` (float): highest value

### btl_ai_approach_unit

`btl_ai_approach_unit(unit, target_unit, arg3)`

No. 193. Called 2 times in Xillia.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `target_unit` (int): unit in the battle that is the target; one of [SELF](#constants-of-self)
3. `arg3` (int): unknown; often 0

### btl_ai_approach_point

`btl_ai_approach_point(unit, pos, arts)`

No. 194. Called 82 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `pos` (address): address of a position (x, y, z)
3. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_ai_select_magic_arts

`btl_ai_select_magic_arts(unit, situation)`

No. 195. Returns `int`: arts. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `situation` (int): situation

### btl_ai_attack

`btl_ai_attack(unit, arts)`

No. 196. Called 84 times in Xillia, 63 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### get_npc_from_id

`get_npc_from_id(npc_id)`

No. 197. Returns `int`: character or object (gadget) by its number. Called 72 times in Xillia, 156 times in Xillia 2.

1. `npc_id` (text): npc id

### get_npc_ai_string

`get_npc_ai_string(id)`

No. 198. Returns `int`: ai string. Called 24 times in Xillia, 13 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### split_string

`split_string(text1, index, text2, separator)`

No. 199. Called 111 times in Xillia, 1,968 times in Xillia 2.

1. `text1` (address): text, filled in by the function; often 0
2. `index` (int): index; often 1, 2, 3, 4, 0
3. `text2` (text): text
4. `separator` (text): characters that separate the parts

### split_string_max

`split_string_max(text, separator)`

No. 200. Returns `int`: number of entries. Called 58 times in Xillia, 40 times in Xillia 2.

1. `text` (text): text
2. `separator` (text): characters that separate the parts

### atoi

`atoi(text)`

No. 201. Returns `int`: number. Called 8 times in Xillia, 1,874 times in Xillia 2.

1. `text` (text): text

### atof

`atof(text)`

No. 202. Returns `float`: number. Called 38 times in Xillia, 19 times in Xillia 2.

1. `text` (text): text

### is_suspend

`is_suspend(id, wait)`

No. 203. Returns `int`: suspended. Called 2,541 times in Xillia, 859 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `wait` (int): what is waited for; one of [SUSPEND](#constants-of-suspend)

### suspend_timelimit

`suspend_timelimit(arg1, arg2, arg3)`

No. 204. Called 12 times in Xillia, 6 times in Xillia 2.

1. `arg1` (int): unknown; often 3, 13
2. `arg2` (int): unknown; often 0x7fffffff
3. `arg3` (int): unknown; often 600

### get_move_pos_length_from_end

`get_move_pos_length_from_end(id)`

No. 205. Returns `float`: rest length. Called 44 times in Xillia, 43 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### is_instance_gadget

`is_instance_gadget(id)`

No. 206. Returns `int`: exists. Called 7,130 times in Xillia, 2,382 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_move_pos_hit_end

`set_move_pos_hit_end(id, enable)`

No. 209. Called 10 times in Xillia, 5 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `enable` (int): 1 on, 0 off; often 1

### set_move_pos_pause_from_motion

`set_move_pos_pause_from_motion(id, motion_name)`

No. 210. Called 22 times in Xillia, 11 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `motion_name` (text): name of the motion

### btl_set_var

`btl_set_var(unit, var, value)`

No. 211. Called 368 times in Xillia, 555 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `var` (int): var; one of [UNIT_VAR](#constants-of-unit_var)
3. `value` (int): depends on argument 2; often 0, 100, 2, 3, 400, 150

### btl_get_var

`btl_get_var(unit, var)`

No. 212. Returns `int`: depends on argument 2. Called 244 times in Xillia, 279 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `var` (int): var; one of [UNIT_VAR](#constants-of-unit_var)

### btl_set_flag

`btl_set_flag(unit, flag, enable)`

No. 213. Called 1,628 times in Xillia, 2,081 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `flag` (int): flag; one of [UNIT_FLAG](#constants-of-unit_flag)
3. `enable` (int): 1 on, 0 off; often 0, 1

### btl_get_flag

`btl_get_flag(unit, flag)`

No. 214. Returns `int`: depends on argument 2. Called 932 times in Xillia, 1,342 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `flag` (int): flag; one of [UNIT_FLAG](#constants-of-unit_flag)

### btl_get_unit_distance

`btl_get_unit_distance(unit, target_unit, origin)`

No. 215. Returns `float`: distance. Called 90 times in Xillia, 79 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `target_unit` (int): unit in the battle that is the target; one of [SELF](#constants-of-self)
3. `origin` (int): origin (1 yes, 0 no); often 1, 0

### btl_get_unit_direction

`btl_get_unit_direction(unit, target_unit)`

No. 216. Returns `int`: direction. Called 226 times in Xillia, 96 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `target_unit` (int): unit in the battle that is the target; one of [SELF](#constants-of-self)

### btl_ai_link_approach_master

`btl_ai_link_approach_master(unit)`

No. 217. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_ai_link_opposite_target

`btl_ai_link_opposite_target(unit)`

No. 218. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### get_matrix

`get_matrix(id, mtx, transform, arg4)`

No. 219. Called 822 times in Xillia, 318 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `mtx` (address of `Matrix`): 4x4 matrix, filled in by the function
3. `transform` (int): bone or part of the model (guess); often 0, 10517, 1, 10346, 10367, 10365
4. `arg4` (int): unknown; often 1, 0

### btl_get_frame_count

`btl_get_frame_count()`

No. 220. Returns `u32`. Called 6 times in Xillia, 68 times in Xillia 2.

### btl_effect_call_extrafunc

`btl_effect_call_extrafunc(arg1, arg2, arg3)`

No. 221. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 0

### set_event_cut_info

`set_event_cut_info(cut_no, start_frame, end_frame, [arg4])`

No. 222. Called 1,668 times in Xillia, 479 times in Xillia 2.

1. `cut_no` (int): cut no; often 1, 0, 2, 3, 4, 5
2. `start_frame` (int): start frame; often 0, 1
3. `end_frame` (int): end frame; often 0
4. `arg4` (int): unknown; often 0; optional

### reset_dynamics

`reset_dynamics()`

No. 223. Called 8,331 times in Xillia, 1,552 times in Xillia 2.

### force_repeat_particles

`force_repeat_particles()`

No. 224. Does nothing in the PC version. Called 56 times in Xillia, 3 times in Xillia 2.

### set_random_time_map

`set_random_time_map()`

No. 225. Called 2 times in Xillia, once in Xillia 2.

### gamepad_get_analog

`gamepad_get_analog(pad, analog)`

No. 226. Returns `float`: analog value. Called 29 times in Xillia, 31 times in Xillia 2.

1. `pad` (int): controller
2. `analog` (int): analog; one of [ANALOG](#constants-of-analog)

### get_string

`get_string(table_name, string_name)`

No. 227. Returns `int`: string. Called 1,372 times in Xillia, 3,042 times in Xillia 2.

1. `table_name` (text): table name
2. `string_name` (text): string name

### set_traction_fixed

`set_traction_fixed(id, enable)`

No. 228. Called 28 times in Xillia, 15 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `enable` (int): 1 on, 0 off; often 1

### btl_camera_begin_fix

`btl_camera_begin_fix()`

No. 229. Called 266 times in Xillia, 435 times in Xillia 2.

### btl_camera_end_fix

`btl_camera_end_fix()`

No. 230. Called 412 times in Xillia, 523 times in Xillia 2.

### btl_camera_set_fix_type

`btl_camera_set_fix_type(type)`

No. 231. Called 302 times in Xillia, 493 times in Xillia 2.

1. `type` (int): type; one of [CAMERA_FIX](#constants-of-camera_fix)

### btl_camera_set_fix_unit

`btl_camera_set_fix_unit(unit)`

No. 232. Called 392 times in Xillia, 600 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_camera_set_fix_pos

`btl_camera_set_fix_pos(x, y, z)`

No. 233. Called 990 times in Xillia, 1,594 times in Xillia 2.

1. `x` (float): position on the x axis
2. `y` (float): height
3. `z` (float): position on the z axis

### btl_camera_set_fix_rot

`btl_camera_set_fix_rot(rot_x, rot_y, rot_z)`

No. 234. Called 1,066 times in Xillia, 1,434 times in Xillia 2.

1. `rot_x` (float): address of a rotation (x, y, z)
2. `rot_y` (float): address of a rotation (x, y, z); often 0x80000000
3. `rot_z` (float): address of a rotation (x, y, z)

### btl_camera_set_fix_dist

`btl_camera_set_fix_dist(distance)`

No. 235. Called 1,090 times in Xillia, 1,488 times in Xillia 2.

1. `distance` (float): distance

### btl_camera_set_fix_frame

`btl_camera_set_fix_frame(frames)`

No. 236. Called 12 times in Xillia, 93 times in Xillia 2.

1. `frames` (float): duration in frames (guess)

### btl_camera_set_fix_rate

`btl_camera_set_fix_rate(rate)`

No. 237. Called 1,088 times in Xillia, 1,384 times in Xillia 2.

1. `rate` (float): factor

### btl_camera_hold_fix_pos

`btl_camera_hold_fix_pos(enable)`

No. 238. Called 96 times in Xillia, 100 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 1, 0

### btl_camera_hold_fix_eye

`btl_camera_hold_fix_eye(enable)`

No. 239. Called 108 times in Xillia, 131 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 1, 0

### btl_effect_get_param_i

`btl_effect_get_param_i(effect, param)`

No. 240. Returns `int`: depends on argument 2. Called 22 times in Xillia, 12 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [EFFECT_GET](#constants-of-effect_get)

### btl_effect_get_param_f

`btl_effect_get_param_f(effect, param)`

No. 241. Returns `float`: depends on argument 2. Called 22 times in Xillia, 11 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [EFFECT_GET](#constants-of-effect_get)

### btl_effect_get_param_p

`btl_effect_get_param_p(effect, param)`

No. 242. Returns `void *`: depends on argument 2. Called 62 times in Xillia, 49 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)
2. `param` (int): number of the setting; one of [EFFECT_GET](#constants-of-effect_get)

### set_terrain_mask

`set_terrain_mask(id, arg2, arg3)`

No. 243. Called 24 times in Xillia, 12 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### party_in

`party_in(chara_id)`

No. 245. Called 10 times in Xillia, 21 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### party_out

`party_out(chara_id)`

No. 246. Called 6 times in Xillia, 16 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### is_party

`is_party(chara_id)`

No. 247. Called 18 times in Xillia, 4,072 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### set_party_order

`set_party_order(order, chara_id)`

No. 248. Called 6 times in Xillia, 4 times in Xillia 2.

1. `order` (int): place in the party; often 3
2. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### get_party_order

`get_party_order(chara_id)`

No. 249. Returns `u32`: place in the party. Called 7 times in Xillia, 476 times in Xillia 2.

1. `chara_id` (int): character; often 9

### get_party_id

`get_party_id(party_index)`

No. 250. Returns `int`: character. Called 41 times in Xillia, 785 times in Xillia 2.

1. `party_index` (int): place in the party; often 0, 3, 1

### save_party_order

`save_party_order(backup_no)`

No. 251. Called 6 times in Xillia, 6 times in Xillia 2.

1. `backup_no` (int): backup no; often 0

### load_party_order

`load_party_order(backup_no)`

No. 252. Called 6 times in Xillia, 10 times in Xillia 2.

1. `backup_no` (int): backup no; often 0

### set_party_top

`set_party_top(chara_id)`

No. 253. Called 5 times in Xillia, 11 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### get_party_top

`get_party_top()`

No. 254. Returns `int`: leader id, one of [CHARA](#constants-of-chara). Called 337 times in Xillia, 56 times in Xillia 2.

### get_party_count

`get_party_count()`

No. 255. Returns `u32`: party count. Called 37 times in Xillia, 1,720 times in Xillia 2.

### force_update_traction

`force_update_traction()`

No. 256. Called 12 times in Xillia, 6 times in Xillia 2.

### is_gamestate

`is_gamestate(state)`

No. 257. Called 24,667 times in Xillia, 9,313 times in Xillia 2.

1. `state` (int): state; one of [GAMESTATE](#constants-of-gamestate)

### cycle

`cycle(angle, min, max)`

No. 260. Returns `float`: angle. Called 52 times in Xillia, 79 times in Xillia 2.

1. `angle` (float): angle
2. `min` (float): lowest value
3. `max` (float): highest value

### message_window

`message_window(text)`

No. 261. Called 2,770 times in Xillia, 1,081 times in Xillia 2.

1. `text` (text): text

### set_scope_actinfo

`set_scope_actinfo(scope_name, info)`

No. 262. Called 168 times in Xillia, 262 times in Xillia 2.

1. `scope_name` (address): name of the trigger area
2. `info` (int): info; one of [ACTINFO](#constants-of-actinfo)

### set_scope_origin

`set_scope_origin(scope_name, id)`

No. 263. Called 6 times in Xillia, 3 times in Xillia 2.

1. `scope_name` (text): name of the trigger area
2. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_scope_enable

`set_scope_enable(scope_name, enable)`

No. 264. Called 94 times in Xillia, 266 times in Xillia 2.

1. `scope_name` (text): name of the trigger area
2. `enable` (int): 1 on, 0 off; often 0, 1

### set_scope_direction

`set_scope_direction(scope_name, dir, arc)`

No. 265. Called 66 times in Xillia, 207 times in Xillia 2.

1. `scope_name` (address): name of the trigger area
2. `dir` (float): direction
3. `arc` (float): arc

### set_scope_lookat

`set_scope_lookat(scope_name, arc)`

No. 266. Called 122 times in Xillia, 249 times in Xillia 2.

1. `scope_name` (address): name of the trigger area
2. `arc` (float): arc

### set_scope_height

`set_scope_height(scope_name, height)`

No. 267. Called 32 times in Xillia, 8 times in Xillia 2.

1. `scope_name` (text): name of the trigger area
2. `height` (float): height

### set_terrain

`set_terrain(terrain_name, file_name, pos, dir)`

No. 268. Called 146 times in Xillia, 130 times in Xillia 2.

1. `terrain_name` (text): name of the ground
2. `file_name` (text): name of the file
3. `pos` (address of `Vec3`): position (x, y, z); often 0
4. `dir` (float): direction

### delete_terrain

`delete_terrain(terrain_name)`

No. 269. Called 84 times in Xillia, 60 times in Xillia 2.

1. `terrain_name` (text): name of the ground

### set_environment

`set_environment(environment_name, frames, tab)`

No. 270. Called 658 times in Xillia, 219 times in Xillia 2.

1. `environment_name` (text): environment name
2. `frames` (int): duration in frames; often 0, 12, 1, 60, 32, 10
3. `tab` (int): tab; often 0, 32

### set_event_camera

`set_event_camera(enable)`

No. 271. Called 1,772 times in Xillia, 1,394 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 1, 0

### btl_camera_fix_immediately

`btl_camera_fix_immediately()`

No. 272. Called 36 times in Xillia, 117 times in Xillia 2.

### set_scope_circle

`set_scope_circle(scope_name, center, radius)`

No. 273. Called 254 times in Xillia, 353 times in Xillia 2.

1. `scope_name` (address): name of the trigger area
2. `center` (address): center
3. `radius` (float): radius

### memset

`memset(buffer, value, size)`

No. 274. Called 1,177 times in Xillia, 9,235 times in Xillia 2.

1. `buffer` (address): address of memory, filled in by the function
2. `value` (int): new value; often 0, -1
3. `size` (int): size in bytes; often 10, 64, 32, 4, 128, 512

### memcpy

`memcpy(buffer, source, size)`

No. 275. Called 19 times in Xillia, 488 times in Xillia 2.

1. `buffer` (address): address of memory, filled in by the function
2. `source` (address): address that is copied from
3. `size` (int): size in bytes; often 2, 3, 144, 64, 24, 12

### memcmp

`memcmp(arg1, source, arg3)`

No. 276. Does nothing in the PC version. Called 34 times in Xillia, 17 times in Xillia 2.

1. `arg1` (address): unknown
2. `source` (address): address that is copied from (guess)
3. `arg3` (int): unknown; often 3, 8, 7

### quake3d

`quake3d(size, frequency, frames)`

No. 277. Called 412 times in Xillia, 400 times in Xillia 2.

1. `size` (address of `Vec3`): size in bytes
2. `frequency` (float): how fast it shakes
3. `frames` (float): duration in frames

### quake2d

`quake2d(size, frequency, frames)`

No. 278. Called 70 times in Xillia, 108 times in Xillia 2.

1. `size` (address of `Vec3`): size in bytes
2. `frequency` (float): how fast it shakes
3. `frames` (float): duration in frames

### cancel_quake

`cancel_quake()`

No. 279. Called 4 times in Xillia, 3 times in Xillia 2.

### cancel_move_pos

`cancel_move_pos(id)`

No. 280. Called 5,408 times in Xillia, 762 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### get_free_name

`get_free_name()`

No. 282. Called 4 times in Xillia, 2 times in Xillia 2.

### set_scope_debug_color

`set_scope_debug_color(arg1, 70)`

No. 283. Does nothing in the PC version. Called 4 times in Xillia, 2 times in Xillia 2.

1. `arg1` (address): unknown
2. `70` (address): 70 (guess)

### set_scope_flag

`set_scope_flag(scope_name, flag, enable)`

No. 284. Called 4 times in Xillia, 2 times in Xillia 2.

1. `scope_name` (address): name of the trigger area
2. `flag` (int): flag; one of [SCOPE_FLAG](#constants-of-scope_flag)
3. `enable` (int): 1 on, 0 off; often 1

### get_thread_update_count

`get_thread_update_count(arg1)`

No. 285. Returns `u32`. Called 8 times in Xillia, 4 times in Xillia 2.

1. `arg1` (int): unknown; often 0

### asinf

`asinf(arg1)`

No. 286. Returns `float`. Called 4 times in Xillia, 6 times in Xillia 2.

1. `arg1` (float): unknown

### acosf

`acosf(value)`

No. 287. Returns `float`. Called 76 times in Xillia, 59 times in Xillia 2.

1. `value` (float): new value (guess)

### powf

`powf(base, exponent)`

No. 288. Returns `float`: strength. Called 2,674 times in Xillia, 845 times in Xillia 2.

1. `base` (float): base (guess)
2. `exponent` (float): exponent (guess)

### clamp

`clamp(value, min, max)`

No. 289. Returns `float`: clamped. Called 413 times in Xillia, 229 times in Xillia 2.

1. `value` (float): new value (guess)
2. `min` (float): lowest value
3. `max` (float): highest value

### minf

`minf(minimum, arg2)`

No. 290. Returns `float`: minimum. Called 4 times in Xillia, 10 times in Xillia 2.

1. `minimum` (float): minimum (guess)
2. `arg2` (float): unknown

### maxf

`maxf(arg1, arg2)`

No. 291. Returns `float`: maximum. Called 2 times in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (float): unknown

### get_motion

`get_motion(id, arg2)`

No. 292. Returns `int`: name of the motion. Called 7,963 times in Xillia, 2,187 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0

### get_gadget_id_from_myself

`get_gadget_id_from_myself()`

No. 293. Called 18 times in Xillia, 9 times in Xillia 2.

### move_dir_force

`move_dir_force(id, dir, frames)`

No. 294. Called 882 times in Xillia, 251 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `dir` (int): direction; often -99
3. `frames` (int): duration in frames; often 360, -1, 720, 180

### screen_capture

`screen_capture()`

No. 295. Called 1,342 times in Xillia, 506 times in Xillia 2.

### crossfade

`crossfade(frames)`

No. 296. Called 1,342 times in Xillia, 506 times in Xillia 2.

1. `frames` (float): duration in frames

### get_gadget_base_radius

`get_gadget_base_radius(id, arg2, arg3)`

No. 298. Called 18 times in Xillia, 9 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown
3. `arg3` (float): unknown

### pause_move_pos

`pause_move_pos(id, pause)`

No. 300. Called 102 times in Xillia, 52 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `pause` (int): 1 paused, 0 running; often 1, 0

### get_encount_symbol_layout

`get_encount_symbol_layout(id)`

No. 301. Returns `void *`. Called 4 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number

### get_terrain_y

`get_terrain_y(ground_y, height, pos)`

No. 302. Returns `int`: 1 if found. Called 4,228 times in Xillia, 2,008 times in Xillia 2.

1. `ground_y` (address): height of the ground, filled in by the function
2. `height` (int): height (guess); often 0
3. `pos` (address of `Vec3`): position (x, y, z)

### get_terrain_walk

`get_terrain_walk(id, diff, arg3, arg4)`

No. 303. Called 6 times in Xillia, 3 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `diff` (address): diff (guess)
3. `arg3` (address): unknown
4. `arg4` (address): unknown

### set_motion_no_blend

`set_motion_no_blend(id, motion_name, start_frame)`

No. 304. Called 2,002 times in Xillia, 661 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `motion_name` (text): name of the motion
3. `start_frame` (float): start frame

### btl_interface_magicarts_name_disp

`btl_interface_magicarts_name_disp()`

No. 309. Called 1,218 times in Xillia, 1,266 times in Xillia 2.

### get_scenario_flag_high

`get_scenario_flag_high()`

No. 310. Returns `int`: scenario high. Called 256 times in Xillia, 118 times in Xillia 2.

### get_scenario_flag_low

`get_scenario_flag_low()`

No. 311. Returns `int`: scenario low. Called 256 times in Xillia, 118 times in Xillia 2.

### set_scenario_flag

`set_scenario_flag(arg1, arg2)`

No. 312. Called 46 times in Xillia, 16 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 120, 270, 10, 170, 430
2. `arg2` (int): unknown; often 10, 20, 11, 30, 40, 999

### get_scenario_bitflag

`get_scenario_bitflag(scenario_flag)`

No. 313. Returns `int`: number of the story flag. Called 381 times in Xillia, 19,016 times in Xillia 2.

1. `scenario_flag` (int): number of the story flag; one of [SCENARIO_FLAG](#constants-of-scenario_flag)

### set_scenario_bitflag

`set_scenario_bitflag(scenario_flag, enable)`

No. 314. Called 636 times in Xillia, 8,553 times in Xillia 2.

1. `scenario_flag` (int): number of the story flag; one of [SCENARIO_FLAG](#constants-of-scenario_flag)
2. `enable` (int): 1 on, 0 off; often 0, 1

### set_gadget_pin

`set_gadget_pin(id, transform, arg3, arg4)`

No. 315. Called 2,396 times in Xillia, 746 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `transform` (int): bone or part of the model; one of [TRANSFORM](#constants-of-transform)
3. `arg3` (int): unknown; often 1
4. `arg4` (int): unknown; often 1

### reset_gadget_pin

`reset_gadget_pin(id)`

No. 316. Called 2,832 times in Xillia, 932 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### btl_effect_group_create

`btl_effect_group_create(owner)`

No. 317. Returns `int`: effect group handle. Called 164 times in Xillia, 250 times in Xillia 2.

1. `owner` (int): unit the effect belongs to; one of [SELF](#constants-of-self)

### btl_effect_group_set_param

`btl_effect_group_set_param(effect_group, param, value)`

No. 318. Called 2,878 times in Xillia, 3,011 times in Xillia 2.

1. `effect_group` (int): effect group handle
2. `param` (int): number of the setting; one of [GROUP_SET](#constants-of-group_set)
3. `value` (int): depends on argument 2; often 0

### btl_effect_group_get_param_i

`btl_effect_group_get_param_i(id, arg2)`

No. 319. Called 6 times in Xillia, 8 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `arg2` (int): unknown; often 4096, 4097

### close_message_window

`close_message_window(frames)`

No. 322. Called 1,352 times in Xillia, 513 times in Xillia 2.

1. `frames` (float): duration in frames

### set_attachment_translate

`set_attachment_translate(id, attachment_name, translate)`

No. 324. Called 387 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (text): attachment name
3. `translate` (address): translate

### get_attachment_translate

`get_attachment_translate(id, attachment_name, translate)`

No. 325. Called 2 times in Xillia, 2 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name
3. `translate` (address): translate, filled in by the function

### set_attachment_rotate

`set_attachment_rotate(id, attachment_name, rotate)`

No. 326. Called 387 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (text): attachment name
3. `rotate` (address): rotate

### get_attachment_rotate

`get_attachment_rotate(id, attachment_name, rotate)`

No. 327. Called 4 times in Xillia, 4 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name
3. `rotate` (address): rotate, filled in by the function

### get_attachment_scale

`get_attachment_scale(id, attachment_name, scale)`

No. 329. Called 2 times in Xillia, 2 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name
3. `scale` (address): address of a size (x, y, z), filled in by the function

### btl_bg_degenerate_color_start

`btl_bg_degenerate_color_start(color, frames)`

No. 330. Returns `int`: number that btl_bg_degenerate_color_start returned. Called 182 times in Xillia, 228 times in Xillia 2.

1. `color` (address of `Color`): color (r, g, b, a)
2. `frames` (float): duration in frames

### btl_bg_degenerate_color_end

`btl_bg_degenerate_color_end(degenerate_id, frames)`

No. 331. Called 182 times in Xillia, 226 times in Xillia 2.

1. `degenerate_id` (int): number that btl_bg_degenerate_color_start returned
2. `frames` (float): duration in frames

### open_message_window_bg

`open_message_window_bg()`

No. 332. Called 2,770 times in Xillia, 1,153 times in Xillia 2.

### close_message_window_bg

`close_message_window_bg()`

No. 333. Called 3,208 times in Xillia, 1,673 times in Xillia 2.

### is_open_message_window

`is_open_message_window()`

No. 334. Called 2,822 times in Xillia, 1,418 times in Xillia 2.

### set_message_window_flag

`set_message_window_flag(message_window_flag)`

No. 335. Called 4,432 times in Xillia, 1,846 times in Xillia 2.

1. `message_window_flag` (int): message window flag; one of [MESSAGE_WINDOW_FLAG](#constants-of-message_window_flag)

### set_message_window_open_frame

`set_message_window_open_frame(frames)`

No. 336. Called 1,268 times in Xillia, 392 times in Xillia 2.

1. `frames` (float): duration in frames

### get_message_window_flag

`get_message_window_flag()`

No. 337. Returns `u32`. Called 1,374 times in Xillia, 709 times in Xillia 2.

### set_message_window_speed

`set_message_window_speed(speed)`

No. 338. Called 2,610 times in Xillia, 1,071 times in Xillia 2.

1. `speed` (int): speed; often 0

### is_gadget_rendered

`is_gadget_rendered(id, arg2)`

No. 339. Called 12 times in Xillia, 7 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 1

### get_game_speed

`get_game_speed()`

No. 340. Returns `float`: game speed. Called 465 times in Xillia 2.

### set_gadget_motion_time

`set_gadget_motion_time(id, motion_time)`

No. 342. Called 2,276 times in Xillia, 704 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `motion_time` (float): time in the motion

### set_gadget_parts_time

`set_gadget_parts_time(id, parts_time)`

No. 343. Called 34 times in Xillia, 26 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `parts_time` (float): parts time

### set_map_camera_position_default

`set_map_camera_position_default(force)`

No. 344. Called 6 times in Xillia, 21 times in Xillia 2.

1. `force` (int): force (1 yes, 0 no); often 1, 0

### set_map_camera_position

`set_map_camera_position(from, at)`

No. 345. Called 108 times in Xillia, 124 times in Xillia 2.

1. `from` (address of `Vec3`): camera position
2. `at` (address of `Vec3`): address of the point the camera looks at

### force_repeat_particles_gadget

`force_repeat_particles_gadget(id, repeat)`

No. 346. Called 62 times in Xillia, 9 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `repeat` (int): 1 repeated; often 200

### get_gadget_motion_speed

`get_gadget_motion_speed(id)`

No. 347. Returns `float`: speed of the motion. Called 1,974 times in Xillia, 559 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_gadget_motion_speed

`set_gadget_motion_speed(id, motion_speed)`

No. 348. Called 9,090 times in Xillia, 4,054 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `motion_speed` (float): speed of the motion

### set_facial_eye

`set_facial_eye(id, motion_name)`

No. 349. Called 1,526 times in Xillia, 669 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `motion_name` (text): name of the motion

### set_facial_mouth

`set_facial_mouth(id, motion_name)`

No. 350. Called 1,526 times in Xillia, 669 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `motion_name` (text): name of the motion

### set_gadget_morph_lerp

`set_gadget_morph_lerp(id, lerp_frames)`

No. 351. Called 2,264 times in Xillia, 859 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `lerp_frames` (float): frames for blending from the last motion

### set_lookat_eye

`set_lookat_eye(id, angle, rate, frames)`

No. 352. Called 492 times in Xillia, 129 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `angle` (float): angle
3. `rate` (float): factor
4. `frames` (float): duration in frames

### get_configuration_paramater

`get_configuration_paramater(param)`

No. 354. Returns `int`: depends on argument 1. Called 154 times in Xillia, 397 times in Xillia 2.

1. `param` (int): number of the setting; one of [CONFIG](#constants-of-config)

### set_configuration_paramater

`set_configuration_paramater(param, value)`

No. 355. Called 3 times in Xillia, 5 times in Xillia 2.

1. `param` (int): number of the setting; one of [CONFIG](#constants-of-config)
2. `value` (int): depends on argument 1; often 0, 1

### get_player_status_i

`get_player_status_i(chara_id, status)`

No. 357. Returns `int`: depends on argument 1. Called 212 times in Xillia, 782 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### get_player_status_f

`get_player_status_f(chara_id, status)`

No. 358. Returns `float`: depends on argument 1. Does nothing in the PC version. Called 6 times in Xillia, 9 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### set_player_status_i

`set_player_status_i(chara_id, status, value)`

No. 359. Called 128 times in Xillia, 95 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)
3. `value` (int): depends on argument 1; often 0, 1, 100, 1850, 250, 340

### get_party_paramater

`get_party_paramater(param)`

No. 361. Returns `int`: depends on argument 1. Called 51 times in Xillia, 51 times in Xillia 2.

1. `param` (int): number of the setting; one of [PARTY_PARAM](#constants-of-party_param)

### set_party_paramater

`set_party_paramater(param, value)`

No. 362. Called 22 times in Xillia, 30 times in Xillia 2.

1. `param` (int): number of the setting; one of [PARTY_PARAM](#constants-of-party_param)
2. `value` (int): depends on argument 1; often 1, 35, 34, 32

### get_play_time

`get_play_time(kind, play_time)`

No. 363. Called 2 times in Xillia, 4 times in Xillia 2.

1. `kind` (int): kind; one of [PLAY_TIME](#constants-of-play_time)
2. `play_time` (address of `SPlayTime`): play time, filled in by the function

### set_play_time

`set_play_time(kind, play_time)`

No. 364. Called 8 times in Xillia, 6 times in Xillia 2.

1. `kind` (int): kind; one of [PLAY_TIME](#constants-of-play_time)
2. `play_time` (address of `SPlayTime`): play time

### disable_npc_from_id

`disable_npc_from_id(npc_name)`

No. 365. Called 348 times in Xillia, 29 times in Xillia 2.

1. `npc_name` (text): npc name

### disable_npc_from_area

`disable_npc_from_area(center, radius)`

No. 366. Called 130 times in Xillia, 28 times in Xillia 2.

1. `center` (address): center
2. `radius` (float): radius

### disable_npc

`disable_npc()`

No. 367. Called 962 times in Xillia, 60 times in Xillia 2.

### enable_npc

`enable_npc()`

No. 368. Called 12 times in Xillia.

### boot_menu

`boot_menu(boot_data)`

No. 369. Called 33 times in Xillia, 34 times in Xillia 2.

1. `boot_data` (address of `SMenuBootData`): boot data

### exit_menu

`exit_menu(exit_data)`

No. 370. Called 31 times in Xillia, 39 times in Xillia 2.

1. `exit_data` (address of `SMenuExitData`): exit data

### new_menu_widget

`new_menu_widget(create_data)`

No. 371. Returns `u32`: widget. Called 27 times in Xillia, 33 times in Xillia 2.

1. `create_data` (address of `SMenuWidgetCreateData`): create data

### delete_menu_widget

`delete_menu_widget(widget)`

No. 372. Called 3 times in Xillia, 4 times in Xillia 2.

1. `widget` (int): widget

### new_menu_control

`new_menu_control(create_data)`

No. 373. Returns `int`: control. Called 87 times in Xillia, 108 times in Xillia 2.

1. `create_data` (address of `SMenuControlCreateData`): create data

### get_menu_widget_id_from_identifier

`get_menu_widget_id_from_identifier(identifier)`

No. 375. Returns `int`: widget. Called 27 times in Xillia, 34 times in Xillia 2.

1. `identifier` (int): identifier

### get_menu_control_id_from_identifier

`get_menu_control_id_from_identifier(identifier)`

No. 376. Returns `int`: control. Called 27 times in Xillia, 34 times in Xillia 2.

1. `identifier` (int): identifier

### get_menu_identifier

`get_menu_identifier(name)`

No. 377. Returns `int`: identifier. Called 59 times in Xillia, 73 times in Xillia 2.

1. `name` (int): name

### gamepad_is_virtual_input

`gamepad_is_virtual_input(mGamepadIndex, mOn, arg3)`

No. 378. Does nothing in the PC version. Called 11 times in Xillia, 11 times in Xillia 2.

1. `mGamepadIndex` (int): mGamepadIndex (guess)
2. `mOn` (int): mOn (guess)
3. `arg3` (int): unknown

### is_multiple_npc

`is_multiple_npc(id)`

No. 379. Called 24 times in Xillia, 12 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_menu_widget_motion_define

`set_menu_widget_motion_define(widget, motion_name)`

No. 380. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget
2. `motion_name` (text): name of the motion

### replace_menu_widget_texture

`replace_menu_widget_texture(widget, texture_name, new_texture)`

No. 381. Does nothing in the PC version. Called 26 times in Xillia, 31 times in Xillia 2.

1. `widget` (int): widget
2. `texture_name` (text): texture name
3. `new_texture` (type unknown): new texture

### reset_menu_widget_texture

`reset_menu_widget_texture(widget, texture_name)`

No. 382. Does nothing in the PC version. Called 20 times in Xillia, 24 times in Xillia 2.

1. `widget` (int): widget
2. `texture_name` (address): texture name

### get_menu_widget_param_i

`get_menu_widget_param_i(widget, param)`

No. 383. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 41 times in Xillia, 51 times in Xillia 2.

1. `widget` (int): widget
2. `param` (int): number of the setting; one of [WIDGET_I](#constants-of-widget_i)

### set_menu_widget_param_i

`set_menu_widget_param_i(widget, param, value)`

No. 384. Does nothing in the PC version. Called 61 times in Xillia, 77 times in Xillia 2.

1. `widget` (int): widget
2. `param` (int): number of the setting; one of [WIDGET_I](#constants-of-widget_i)
3. `value` (int): depends on argument 2; often 1

### get_menu_widget_param_f

`get_menu_widget_param_f(widget, param)`

No. 385. Returns `int`: depends on argument 2. Does nothing in the PC version. Called once in Xillia 2.

1. `widget` (int): widget
2. `param` (int): number of the setting; one of [WIDGET_F](#constants-of-widget_f)

### connect_menu_widget

`connect_menu_widget(widget, parent_widget, transform_name)`

No. 389. Does nothing in the PC version. Called 16 times in Xillia, 20 times in Xillia 2.

1. `widget` (int): widget
2. `parent_widget` (int): parent widget
3. `transform_name` (address): transform name

### disconnect_menu_widget

`disconnect_menu_widget(widget, parent_widget)`

No. 390. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget
2. `parent_widget` (int): parent widget

### get_menu_control_param_i

`get_menu_control_param_i(control, type, param)`

No. 392. Returns `int`: depends on argument 3. Does nothing in the PC version. Called 151 times in Xillia, 194 times in Xillia 2.

1. `control` (int): control
2. `type` (int): type; one of [MENU_CONTROL](#constants-of-menu_control)
3. `param` (int): number of the setting; one of [CONTROL_I](#constants-of-control_i)

### set_menu_control_param_i

`set_menu_control_param_i(control, type, param, value)`

No. 393. Does nothing in the PC version. Called 279 times in Xillia, 348 times in Xillia 2.

1. `control` (int): control
2. `type` (int): type; one of [MENU_CONTROL](#constants-of-menu_control)
3. `param` (int): number of the setting; one of [CONTROL_I](#constants-of-control_i)
4. `value` (int): depends on argument 3

### set_menu_control_param_f

`set_menu_control_param_f(control, type, param, value)`

No. 395. Does nothing in the PC version. Called 16 times in Xillia, 20 times in Xillia 2.

1. `control` (int): control
2. `type` (int): type; one of [MENU_CONTROL](#constants-of-menu_control)
3. `param` (int): number of the setting; one of [CONTROL_F](#constants-of-control_f)
4. `value` (float): depends on argument 3

### set_menu_control_param_s

`set_menu_control_param_s(control, type, param, value)`

No. 397. Does nothing in the PC version. Called 44 times in Xillia, 52 times in Xillia 2.

1. `control` (int): control
2. `type` (int): type; one of [MENU_CONTROL](#constants-of-menu_control)
3. `param` (int): number of the setting; one of [CONTROL_S](#constants-of-control_s)
4. `value` (type unknown): depends on argument 3; often 0

### change_menu_control_focus

`change_menu_control_focus(control, frames)`

No. 399. Does nothing in the PC version. Called 19 times in Xillia, 24 times in Xillia 2.

1. `control` (int): control
2. `frames` (float): duration in frames

### kill_menu_control_focus

`kill_menu_control_focus(frames)`

No. 400. Does nothing in the PC version. Called 10 times in Xillia, 14 times in Xillia 2.

1. `frames` (float): duration in frames

### set_menu_widget_base_color

`set_menu_widget_base_color(widget, color)`

No. 406. Does nothing in the PC version. Called 10 times in Xillia, 13 times in Xillia 2.

1. `widget` (int): widget
2. `color` (address): address of a color (r, g, b, a)

### set_menu_widget_motion

`set_menu_widget_motion(widget, motion_name)`

No. 407. Does nothing in the PC version. Called 26 times in Xillia, 33 times in Xillia 2.

1. `widget` (int): widget
2. `motion_name` (text): name of the motion

### get_menu_widget_param_v

`get_menu_widget_param_v(widget, param, value)`

No. 408. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget
2. `param` (int): number of the setting; one of [WIDGET_V](#constants-of-widget_v)
3. `value` (address): depends on argument 2, filled in by the function

### set_menu_widget_param_v

`set_menu_widget_param_v(widget, param, value)`

No. 409. Does nothing in the PC version. Called 21 times in Xillia, 15 times in Xillia 2.

1. `widget` (int): widget
2. `param` (int): number of the setting; one of [WIDGET_V](#constants-of-widget_v)
3. `value` (address): depends on argument 2

### get_menu_environment

`get_menu_environment(param)`

No. 413. Returns `int`: depends on argument 1. Does nothing in the PC version. Called 12 times in Xillia, 16 times in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_ENV](#constants-of-menu_env)

### set_menu_environment

`set_menu_environment(param, value)`

No. 414. Does nothing in the PC version. Called 10 times in Xillia, 12 times in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_ENV](#constants-of-menu_env)
2. `value` (int): depends on argument 1

### swap_party_order_by_order

`swap_party_order_by_order(arg1, arg2)`

No. 418. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### swap_party_order_by_party_id

`swap_party_order_by_party_id(arg1, arg2)`

No. 419. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### move_menu_control_list

`move_menu_control_list(control, request)`

No. 426. Does nothing in the PC version. Called 92 times in Xillia, 112 times in Xillia 2.

1. `control` (int): control
2. `request` (int): request; one of [LIST_MOVE](#constants-of-list_move)

### get_player_status_rate_i

`get_player_status_rate_i(chara_id, status)`

No. 427. Returns `int`: factor. Called 6 times in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### get_player_status_rate_f

`get_player_status_rate_f(chara_id, status)`

No. 428. Returns `float`: factor. Called 2 times in Xillia, 4 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### fade_menu_widget_scene

`fade_menu_widget_scene(widget, fade_type, frames)`

No. 433. Does nothing in the PC version. Called 52 times in Xillia, 66 times in Xillia 2.

1. `widget` (int): widget
2. `fade_type` (int): fade type; one of [WIDGET_FADE](#constants-of-widget_fade)
3. `frames` (float): duration in frames

### clear_menu_widget_motion

`clear_menu_widget_motion(widget, arg2)`

No. 437. Does nothing in the PC version. Called 3 times in Xillia, 2 times in Xillia 2.

1. `widget` (int): widget
2. `arg2` (int): unknown

### clear_menu_widget_all_motion

`clear_menu_widget_all_motion(arg1)`

No. 438. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### set_menu_widget_motion_global_speed

`set_menu_widget_motion_global_speed(arg1, arg2)`

No. 441. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (float): unknown

### set_menu_widget_motion_time

`set_menu_widget_motion_time(arg1, arg2, arg3)`

No. 443. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (float): unknown

### set_menu_control_string

`set_menu_control_string(control, text, arg3)`

No. 444. Does nothing in the PC version. Called 27 times in Xillia, 34 times in Xillia 2.

1. `control` (int): control
2. `text` (text): text
3. `arg3` (int): unknown

### get_player_status_s

`get_player_status_s(chara_id, status)`

No. 445. Returns `int`: depends on argument 1. Called 15 times in Xillia, 23 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### fade_menu_control_string

`fade_menu_control_string(control, fade_type, frames)`

No. 448. Does nothing in the PC version. Called 52 times in Xillia, 66 times in Xillia 2.

1. `control` (int): control
2. `fade_type` (int): fade type; one of [STRING_FADE](#constants-of-string_fade)
3. `frames` (float): duration in frames

### set_menu_control_string_base_color

`set_menu_control_string_base_color(control, color)`

No. 450. Does nothing in the PC version. Called 5 times in Xillia, 9 times in Xillia 2.

1. `control` (int): control
2. `color` (address): address of a color (r, g, b, a)

### is_menu_bit_flag

`is_menu_bit_flag(arg1, arg2)`

No. 451. Does nothing in the PC version. Called 33 times in Xillia, 40 times in Xillia 2.

1. `arg1` (int): unknown; often 1, 0
2. `arg2` (int): unknown

### set_menu_bit_flag

`set_menu_bit_flag(arg1, arg2, arg3)`

No. 452. Does nothing in the PC version. Called 14 times in Xillia, 15 times in Xillia 2.

1. `arg1` (int): unknown; often 1, 0
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### on_menu_bit_flag

`on_menu_bit_flag(arg1, arg2)`

No. 453. Does nothing in the PC version. Called 26 times in Xillia, 33 times in Xillia 2.

1. `arg1` (int): unknown; often 1
2. `arg2` (int): unknown

### is_fade_menu_widget_scene

`is_fade_menu_widget_scene(widget)`

No. 456. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget

### new_menu_widget_instance

`new_menu_widget_instance(widget)`

No. 459. Returns `u32`: widget. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

1. `widget` (int): widget

### get_menu_control_list_cursor_position_by_index

`get_menu_control_list_cursor_position_by_index(arg1, arg2, arg3)`

No. 460. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### is_menu_end_condition

`is_menu_end_condition()`

No. 461. Does nothing in the PC version. Called 26 times in Xillia, 33 times in Xillia 2.

### run_assertion

`run_assertion(arg1)`

No. 462. Does nothing in the PC version. Called 23 times in Xillia 2.

1. `arg1` (text): unknown

### set_attachment_transform

`set_attachment_transform(id, attachment_name, transform)`

No. 463. Called 179 times in Xillia, 401 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (text): attachment name
3. `transform` (int): bone or part of the model

### get_attachment_transform

`get_attachment_transform(id, attachment_name)`

No. 464. Returns `u32`: bone or part of the model. Does nothing in the PC version. Called 9 times in Xillia, 9 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name

### get_menu_definition_string

`get_menu_definition_string(definition_name)`

No. 465. Returns `int`: definition. Does nothing in the PC version. Called 27 times in Xillia, 33 times in Xillia 2.

1. `definition_name` (text): definition name

### get_menu_definition_float

`get_menu_definition_float(definition_name)`

No. 466. Returns `int`: definition. Does nothing in the PC version. Called 13 times in Xillia, 14 times in Xillia 2.

1. `definition_name` (text): definition name

### get_menu_definition_move

`get_menu_definition_move(definition_name, move)`

No. 467. Does nothing in the PC version. Called 6 times in Xillia, 8 times in Xillia 2.

1. `definition_name` (text): definition name
2. `move` (address of `SMenuDefinitionMoveData`): move, filled in by the function

### get_menu_definition_fade

`get_menu_definition_fade(definition_name, fade)`

No. 468. Does nothing in the PC version. Called 7 times in Xillia, 7 times in Xillia 2.

1. `definition_name` (text): definition name
2. `fade` (address of `SMenuDefinitionFadeData`): fade, filled in by the function

### get_menu_definition_string_dictionary

`get_menu_definition_string_dictionary(definition_name)`

No. 470. Returns `int`: text. Does nothing in the PC version. Called 16 times in Xillia, 28 times in Xillia 2.

1. `definition_name` (text): definition name

### is_menu_command_input

`is_menu_command_input(mGamepadIndex, mPress, command, check)`

No. 472. Returns `int`: is input. Does nothing in the PC version. Called 84 times in Xillia, 105 times in Xillia 2.

1. `mGamepadIndex` (type unknown): mGamepadIndex (guess)
2. `mPress` (int): mPress (guess)
3. `command` (text): address of the command structure
4. `check` (int): check; one of [COMMAND_INPUT](#constants-of-command_input)

### set_menu_focus_param_i

`set_menu_focus_param_i(param, cursor_move_type)`

No. 474. Does nothing in the PC version. Called 29 times in Xillia, 28 times in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_FOCUS_I](#constants-of-menu_focus_i)
2. `cursor_move_type` (int): cursor move type; one of [CURSOR_MOVE](#constants-of-cursor_move)

### is_menu_widget_motion_end

`is_menu_widget_motion_end(widget, arg2)`

No. 477. Returns `int`: is motion end. Does nothing in the PC version. Called once in Xillia, 2 times in Xillia 2.

1. `widget` (int): widget
2. `arg2` (int): unknown

### get_menu_environment_f

`get_menu_environment_f(param)`

No. 478. Returns `int`: depends on argument 1. Does nothing in the PC version. Called 46 times in Xillia, 62 times in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_ENV_F](#constants-of-menu_env_f)

### set_menu_environment_f

`set_menu_environment_f(param, value)`

No. 479. Does nothing in the PC version. Called 14 times in Xillia, 14 times in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_ENV_F](#constants-of-menu_env_f)
2. `value` (float): depends on argument 1

### move_menu_widget_scene_by_define

`move_menu_widget_scene_by_define(widget, move_name)`

No. 480. Does nothing in the PC version. Called 5 times in Xillia, 6 times in Xillia 2.

1. `widget` (int): widget
2. `move_name` (text): move name

### fade_menu_widget_scene_by_define

`fade_menu_widget_scene_by_define(widget, fade_name)`

No. 481. Does nothing in the PC version. Called 6 times in Xillia, 7 times in Xillia 2.

1. `widget` (int): widget
2. `fade_name` (text): fade name

### set_menu_control_string_by_define

`set_menu_control_string_by_define(arg1, arg2, arg3)`

No. 482. Does nothing in the PC version. Called 25 times in Xillia, 30 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (text): unknown
3. `arg3` (int): unknown

### fade_menu_control_string_by_define

`fade_menu_control_string_by_define(control, fade_name)`

No. 484. Does nothing in the PC version. Called 2 times in Xillia, 4 times in Xillia 2.

1. `control` (int): control
2. `fade_name` (text): fade name

### set_menu_control_string_param_by_define

`set_menu_control_string_param_by_define(arg1, definition_name)`

No. 485. Does nothing in the PC version. Called 23 times in Xillia, 28 times in Xillia 2.

1. `arg1` (int): unknown
2. `definition_name` (text): definition name (guess)

### set_menu_control_string_by_command

`set_menu_control_string_by_command(arg1, arg2, arg3)`

No. 486. Does nothing in the PC version. Called 19 times in Xillia, 24 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (text): unknown
3. `arg3` (int): unknown

### get_menu_definition_pack_color

`get_menu_definition_pack_color(definition_name, pack_color)`

No. 488. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `definition_name` (text): definition name
2. `pack_color` (address): pack color, filled in by the function

### get_scenario_route

`get_scenario_route()`

No. 489. Returns `int`: route. Called 70 times in Xillia, 27 times in Xillia 2.

### is_terrain

`is_terrain(arg1)`

No. 490. Does nothing in the PC version. Called 24 times in Xillia 2.

1. `arg1` (text): unknown

### set_menu_widget_visibility_always

`set_menu_widget_visibility_always(widget, transform_name, visible)`

No. 492. Does nothing in the PC version. Called 25 times in Xillia, 30 times in Xillia 2.

1. `widget` (int): widget
2. `transform_name` (address): transform name
3. `visible` (int): visible

### set_instance

`set_instance(id, name, x, y, z, dir)`

No. 495. Called 22 times in Xillia, 465 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number (guess)
2. `name` (int): name
3. `x` (int): position on the x axis (guess)
4. `y` (int): height (guess)
5. `z` (int): position on the z axis (guess)
6. `dir` (int): direction (guess)

### get_menu_definition_color

`get_menu_definition_color(definition_name, color)`

No. 496. Does nothing in the PC version. Called 10 times in Xillia, 14 times in Xillia 2.

1. `definition_name` (text): definition name
2. `color` (address): address of a color (r, g, b, a), filled in by the function

### get_blink_motion

`get_blink_motion(id)`

No. 497. Returns `int`: blink motion. Called 698 times in Xillia, 232 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### vec_length_xz

`vec_length_xz(vec)`

No. 498. Returns `int`: length. Called 40 times in Xillia, 33 times in Xillia 2.

1. `vec` (address of `Vec3`): vector (x, y, z)

### vec_length_sq_xz

`vec_length_sq_xz(vec)`

No. 499. Returns `float`: length sq. Called 494 times in Xillia, 463 times in Xillia 2.

1. `vec` (address of `Vec3`): vector (x, y, z)

### vec_normalize_xz

`vec_normalize_xz(vec1, vec2)`

No. 501. Called 486 times in Xillia, 620 times in Xillia 2.

1. `vec1` (address): address of a vector (x, y, z), filled in by the function
2. `vec2` (address): address of a vector (x, y, z)

### vec_rotate_x

`vec_rotate_x(arg1, arg2, arg3)`

No. 502. Called 12 times in Xillia, 13 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (address): unknown
3. `arg3` (float): unknown

### vec_rotate_y

`vec_rotate_y(vec1, vec2, angle)`

No. 503. Called 512 times in Xillia, 640 times in Xillia 2.

1. `vec1` (address of `Vec3`): vector (x, y, z), filled in by the function
2. `vec2` (address of `Vec3`): vector (x, y, z)
3. `angle` (float): angle

### vec_rotate_z

`vec_rotate_z(arg1, arg2, arg3)`

No. 504. Called 12 times in Xillia, 19 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (address): unknown
3. `arg3` (float): unknown

### vec_rotate_axis

`vec_rotate_axis(arg1, arg2, normal, arg4)`

No. 505. Called 32 times in Xillia, 21 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (address): unknown
3. `normal` (address): normal (guess)
4. `arg4` (float): unknown

### btl_bg_get_radius

`btl_bg_get_radius()`

No. 506. Returns `float`: field radius. Called 1,182 times in Xillia, 1,304 times in Xillia 2.

### get_menu_environment_s

`get_menu_environment_s(param)`

No. 507. Returns `int`: depends on argument 1. Called 58 times in Xillia, 73 times in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_ENV_S](#constants-of-menu_env_s)

### get_item_data_paramater_i

`get_item_data_paramater_i(item_id, param)`

No. 509. Returns `int`: depends on argument 2. Called 123 times in Xillia, 156 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `param` (int): number of the setting; one of [ITEM_DATA](#constants-of-item_data)

### get_item_data_paramater_s

`get_item_data_paramater_s(item_id, param)`

No. 510. Returns `int`: depends on argument 2. Called 102 times in Xillia, 1,212 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `param` (int): number of the setting; one of [ITEM_DATA](#constants-of-item_data)

### get_item_num

`get_item_num(item_id)`

No. 511. Returns `int`: item count. Called 65 times in Xillia, 60 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)

### set_item_num

`set_item_num(item_id, item_count)`

No. 512. Called 4 times in Xillia, 5 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `item_count` (int): item count; often 99

### add_item_num

`add_item_num(item_id, item_count)`

No. 513. Called 22 times in Xillia, 132 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `item_count` (int): item count; often -1, 1, 2, 3

### set_all_item_num_debug

`set_all_item_num_debug(arg1)`

No. 514. Does nothing in the PC version. Called 4 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown; often 99

### btl_get_pos_distance

`btl_get_pos_distance(unit, pos)`

No. 515. Returns `float`: distance. Called 8 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `pos` (address): address of a position (x, y, z)

### btl_get_pos_direction

`btl_get_pos_direction(unit, pos)`

No. 516. Returns `float`: direction. Called 2 times in Xillia, once in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `pos` (address): address of a position (x, y, z)

### change_menu_demo

`change_menu_demo(arg1, arg2)`

No. 517. Does nothing in the PC version. Called 30 times in Xillia, 54 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 1
2. `arg2` (int): unknown; often 0

### is_menu_demo

`is_menu_demo()`

No. 518. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

### replace_string

`replace_string(format, arg2, arg3, arg4)`

No. 519. Does nothing in the PC version. Called 23 times in Xillia, 26 times in Xillia 2.

1. `format` (text): text with printf placeholders such as %d and %s (guess)
2. `arg2` (int): unknown; often 63
3. `arg3` (text): unknown
4. `arg4` (address): unknown

### btl_entry_enemy

`btl_entry_enemy(unit_id, group, immediately, pos, dir)`

No. 527. Returns `int`: enemy. Called 74 times in Xillia, 40 times in Xillia 2.

1. `unit_id` (int): unit in the battle; one of [UNIT_ID](#constants-of-unit_id)
2. `group` (int): group; often 0
3. `immediately` (int): 1 at once; often 0, 1
4. `pos` (int): address of a position (x, y, z); often 0
5. `dir` (float): direction

### request_get_item_normal

`request_get_item_normal(item_id, item_count, return_type)`

No. 528. Returns `u32`. Called 26 times in Xillia, 54 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `item_count` (int): item count; often 1, -1
3. `return_type` (int): return type; often 0

### request_get_gald_normal

`request_get_gald_normal(item_count, return_type)`

No. 529. Returns `u32`. Called 6 times in Xillia, 27 times in Xillia 2.

1. `item_count` (int): item count (guess)
2. `return_type` (int): return type; often 0

### request_get_item_event

`request_get_item_event(item_id, arg2, return_type)`

No. 530. Called 10 times in Xillia.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `arg2` (int): unknown; often 1
3. `return_type` (int): return type; often 0

### request_get_gald_event

`request_get_gald_event(arg1, return_type)`

No. 531. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `return_type` (int): return type; often 0

### is_request_get_working

`is_request_get_working(handle)`

No. 532. Called 32 times in Xillia, 78 times in Xillia 2.

1. `handle` (int): handle

### is_get_request_get

`is_get_request_get(handle)`

No. 533. Called 14 times in Xillia 2.

1. `handle` (int): handle

### btl_set_element_damage_rate

`btl_set_element_damage_rate(unit, element, damage_rate)`

No. 534. Called 80 times in Xillia, 162 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `element` (int): element; one of [ELEMENT](#constants-of-element)
3. `damage_rate` (float): factor for the damage

### btl_get_element_damage_rate

`btl_get_element_damage_rate(unit, element, arg3)`

No. 535. Returns `float`: factor for the damage. Called 4 times in Xillia, 62 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `element` (int): element; one of [ELEMENT](#constants-of-element)
3. `arg3` (int): unknown; often 0

### attach_menu_control_list_adapter

`attach_menu_control_list_adapter(control, adapter)`

No. 537. Does nothing in the PC version. Called 3 times in Xillia, once in Xillia 2.

1. `control` (int): control
2. `adapter` (int): adapter

### get_menu_control_list_view_list

`get_menu_control_list_view_list(arg1, arg2, arg3, arg4)`

No. 539. Does nothing in the PC version. Called 18 times in Xillia, 22 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown; often 1, 0

### btl_attach_unit

`btl_attach_unit(unit, transform, parent_unit, parent_transform, offset, rot, only_pos)`

No. 540. Called 58 times in Xillia, 45 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `transform` (int): bone or part of the model; one of [TRANSFORM](#constants-of-transform)
3. `parent_unit` (int): parent unit; one of [SELF](#constants-of-self)
4. `parent_transform` (int): parent transform; one of [TRANSFORM](#constants-of-transform)
5. `offset` (int): address of a shift (x, y, z); often 0
6. `rot` (int): address of a rotation (x, y, z); often 0
7. `only_pos` (int): 1 only the position, not the rotation (1 yes, 0 no); often 0, 1

### btl_detach_unit

`btl_detach_unit(unit, parent_unit)`

No. 541. Called 112 times in Xillia, 76 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `parent_unit` (int): parent unit; one of [SELF](#constants-of-self)

### delete_emotional_balloon

`delete_emotional_balloon(id)`

No. 542. Called 90 times in Xillia, 148 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_emotional_balloon

`set_emotional_balloon(id, balloon, arg3)`

No. 543. Called 150 times in Xillia, 270 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `balloon` (int): balloon; one of [BALLOON](#constants-of-balloon)
3. `arg3` (int): unknown; often 0, 1

### update_menu_control_list_adapter

`update_menu_control_list_adapter(control, arg2)`

No. 544. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `control` (int): control
2. `arg2` (int): unknown

### get_menu_definition_int

`get_menu_definition_int(definition_name)`

No. 545. Returns `int`: definition. Does nothing in the PC version. Called 22 times in Xillia, 27 times in Xillia 2.

1. `definition_name` (text): definition name

### system_window

`system_window(text, select_text, window_flag, cursor_index)`

No. 546. Returns `int`: window. Called 615 times in Xillia, 833 times in Xillia 2.

1. `text` (text): text
2. `select_text` (int): choices, separated by a character; often 0
3. `window_flag` (int): flags for the look and buttons of the window; one of [SYSTEM_WINDOW_FLAG](#constants-of-system_window_flag)
4. `cursor_index` (int): choice the cursor starts on; often 0, 1

### is_open_system_window

`is_open_system_window()`

No. 547. Called 230 times in Xillia, 174 times in Xillia 2.

### get_system_window_result_index

`get_system_window_result_index()`

No. 548. Returns `u32`: selected. Called 436 times in Xillia, 457 times in Xillia 2.

### get_system_window_result_operation

`get_system_window_result_operation()`

No. 549. Returns `u32`: operation. Called 413 times in Xillia, 439 times in Xillia 2.

### is_menu_widget

`is_menu_widget(widget)`

No. 551. Does nothing in the PC version. Called 4 times in Xillia, 4 times in Xillia 2.

1. `widget` (int): widget

### is_menu_control

`is_menu_control(control)`

No. 552. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `control` (int): control

### get_player_status

`get_player_status(chara_id, arg2)`

No. 555. Does nothing in the PC version. Called 14 times in Xillia, 19 times in Xillia 2.

1. `chara_id` (int): character (guess)
2. `arg2` (address): unknown

### check_player_condition

`check_player_condition(chara_id, condition, arg3)`

No. 557. Returns `int`: has condition. Called 48 times in Xillia, 16 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `condition` (int): condition; one of [PLAYER_CONDITION](#constants-of-player_condition)
3. `arg3` (int): on or off (1 or 0); often 0

### is_menu_control_list_view_item_index

`is_menu_control_list_view_item_index(arg1, arg2)`

No. 558. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### btl_get_magic_arts_kind

`btl_get_magic_arts_kind(arts)`

No. 559. Returns `int`: arts kind, one of [ARTS_KIND](#constants-of-arts_kind). Called 1,068 times in Xillia, 1,171 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_get_magic_arts_target

`btl_get_magic_arts_target(arts)`

No. 560. Called 80 times in Xillia, 62 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_effect_count

`btl_effect_count()`

No. 561. Called 6 times in Xillia, 3 times in Xillia 2.

### btl_effect_get_from_index

`btl_effect_get_from_index(index)`

No. 562. Called 6 times in Xillia, 3 times in Xillia 2.

1. `index` (int): index

### convert_menu_control_list_item_to_view

`convert_menu_control_list_item_to_view(arg1, arg2)`

No. 563. Does nothing in the PC version. Called 16 times in Xillia, 21 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### move_menu_widget_scene_by_position

`move_menu_widget_scene_by_position(widget, pos, frames)`

No. 564. Does nothing in the PC version. Called once in Xillia, 2 times in Xillia 2.

1. `widget` (int): widget
2. `pos` (address): address of a position (x, y, z)
3. `frames` (int): duration in frames

### set_menu_control_string_by_command_define

`set_menu_control_string_by_command_define(arg1, arg2, arg3)`

No. 565. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (text): unknown
3. `arg3` (int): unknown

### get_menu_widget_position_from_transform

`get_menu_widget_position_from_transform(widget, pos, transform_name, arg4, arg5)`

No. 566. Does nothing in the PC version. Called 3 times in Xillia, 5 times in Xillia 2.

1. `widget` (int): widget
2. `pos` (address): address of a position (x, y, z), filled in by the function
3. `transform_name` (text): transform name
4. `arg4` (int): unknown
5. `arg5` (int): unknown; often 0, 1

### reset_lookat_eye

`reset_lookat_eye(id, frames)`

No. 567. Called 1,416 times in Xillia, 466 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `frames` (float): duration in frames

### jump_menu_control_focus

`jump_menu_control_focus(control, arg2)`

No. 568. Does nothing in the PC version. Called 6 times in Xillia, 6 times in Xillia 2.

1. `control` (int): control
2. `arg2` (float): unknown

### get_player_equipment

`get_player_equipment(chara_id, equipment)`

No. 569. Called 9 times in Xillia, 10 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `equipment` (address of `SPlayerEquipment`): equipment, filled in by the function

### get_player_attachment

`get_player_attachment(chara_id, attachment)`

No. 570. Does nothing in the PC version. Called 6 times in Xillia, 7 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `attachment` (address of `SPlayerAttachment`): attachment, filled in by the function

### get_thread_count

`get_thread_count()`

No. 571. Returns `u32`: thread count. Called 76 times in Xillia, 59 times in Xillia 2.

### btl_camera_get_rot

`btl_camera_get_rot(arg1)`

No. 573. Called 36 times in Xillia, 12 times in Xillia 2.

1. `arg1` (address): unknown

### set_scenario_route

`set_scenario_route(arg1)`

No. 575. Does nothing in the PC version. Called 6 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown

### get_game_start_data

`get_game_start_data()`

No. 576. Returns `void *`. Called 34 times in Xillia, 16 times in Xillia 2.

### get_base_radius_near

`get_base_radius_near(id)`

No. 577. Called 6 times in Xillia, 3 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### get_base_radius_far

`get_base_radius_far(id)`

No. 578. Called 6 times in Xillia, 3 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_base_radius_near

`set_base_radius_near(id, znear)`

No. 579. Called 6 times in Xillia, 3 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `znear` (int): znear

### set_base_radius_far

`set_base_radius_far(id, znear)`

No. 580. Called 6 times in Xillia, 3 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `znear` (int): znear

### initialize_menu_battle_database

`initialize_menu_battle_database(database)`

No. 581. Does nothing in the PC version. Called 6 times in Xillia, 9 times in Xillia 2.

1. `database` (int): database; one of [MENU_DATABASE](#constants-of-menu_database)

### terminate_menu_battle_database

`terminate_menu_battle_database(database)`

No. 582. Does nothing in the PC version. Called 6 times in Xillia, 9 times in Xillia 2.

1. `database` (int): database; one of [MENU_DATABASE](#constants-of-menu_database)

### get_menu_magic_arts_data_paramater_i

`get_menu_magic_arts_data_paramater_i(arts, param)`

No. 583. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 10 times in Xillia, 23 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)
2. `param` (int): number of the setting; one of [MENU_ARTS](#constants-of-menu_arts)

### get_menu_magic_arts_data_paramater_s

`get_menu_magic_arts_data_paramater_s(arts, param)`

No. 584. Returns `char *`: depends on argument 2. Does nothing in the PC version. Called 5 times in Xillia, 9 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)
2. `param` (int): number of the setting; one of [MENU_ARTS](#constants-of-menu_arts)

### set_menu_widget_icon_texture

`set_menu_widget_icon_texture(widget, texture_name, icon_name)`

No. 585. Does nothing in the PC version. Called 12 times in Xillia, 16 times in Xillia 2.

1. `widget` (int): widget
2. `texture_name` (text): texture name
3. `icon_name` (address): icon name

### get_player_slot_magic_arts

`get_player_slot_magic_arts(chara_id, page, slot, [arg4])`

No. 586. Returns `int`: arts. Called 23 times in Xillia, 8 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `page` (int): page; one of [SLOT_PAGE](#constants-of-slot_page)
3. `slot` (int): slot; one of [SLOT_ARTS](#constants-of-slot_arts)
4. `arg4` (int): unknown; often 0; optional

### set_player_slot_magic_arts

`set_player_slot_magic_arts(chara_id, page, slot, arts, [arg5])`

No. 587. Called 21 times in Xillia, 5 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `page` (int): page; one of [SLOT_PAGE](#constants-of-slot_page)
3. `slot` (int): slot; one of [SLOT_ARTS](#constants-of-slot_arts)
4. `arts` (int): arts; one of [ARTS](#constants-of-arts)
5. `arg5` (int): unknown; often 1285; optional

### get_player_slot_shortcut_user

`get_player_slot_shortcut_user(chara_id, page, slot, [arg4])`

No. 588. Returns `int`: user id. Called 12 times in Xillia, 4 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `page` (int): page; one of [SLOT_PAGE](#constants-of-slot_page)
3. `slot` (int): slot; one of [SLOT_SHORTCUT](#constants-of-slot_shortcut)
4. `arg4` (int): unknown; optional

### get_player_slot_shortcut_magic_arts

`get_player_slot_shortcut_magic_arts(chara_id, page, slot, [arg4])`

No. 589. Returns `int`: arts. Called 12 times in Xillia, 4 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `page` (int): page; one of [SLOT_PAGE](#constants-of-slot_page)
3. `slot` (int): slot; one of [SLOT_SHORTCUT](#constants-of-slot_shortcut)
4. `arg4` (int): unknown; optional

### set_player_slot_shortcut

`set_player_slot_shortcut(chara_id, page, slot, arts, user_id, [arg6])`

No. 590. Called 9 times in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `page` (int): page; one of [SLOT_PAGE](#constants-of-slot_page)
3. `slot` (int): slot; one of [SLOT_SHORTCUT](#constants-of-slot_shortcut)
4. `arts` (int): arts; one of [ARTS](#constants-of-arts)
5. `user_id` (int): user id; one of [CHARA](#constants-of-chara)
6. `arg6` (int): unknown; optional

### move_pos_spline_param

`move_pos_spline_param(id, points, point_count, frames, blendtime, arg6, arg7, [arg8])`

No. 591. Called 1,504 times in Xillia, 1,120 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `points` (address): address of a list of positions
3. `point_count` (int): number of positions; often 1
4. `frames` (float): duration in frames (guess)
5. `blendtime` (float): frames for blending
6. `arg6` (int): unknown; often 0
7. `arg7` (int): unknown; often 0, 1
8. `arg8` (float): unknown; optional

### suspend_not

`suspend_not(arg1, arg2)`

No. 592. Called 12 times in Xillia, 7 times in Xillia 2.

1. `arg1` (int): unknown; often 8
2. `arg2` (int): unknown; often 13, 4

### get_menu_variable_integer

`get_menu_variable_integer(target, variable_name)`

No. 593. Returns `int`: new value. Does nothing in the PC version. Called 13 times in Xillia, 15 times in Xillia 2.

1. `target` (int): target; one of [VARIABLE_SET](#constants-of-variable_set)
2. `variable_name` (text): variable name

### get_menu_variable_string

`get_menu_variable_string(target, variable_name, text, size)`

No. 599. Does nothing in the PC version. Called once in Xillia, 2 times in Xillia 2.

1. `target` (int): target; one of [VARIABLE_SET](#constants-of-variable_set)
2. `variable_name` (text): variable name
3. `text` (address): text, filled in by the function
4. `size` (int): size in bytes

### set_menu_variable_integer

`set_menu_variable_integer(target, variable_name, value, arg4)`

No. 600. Does nothing in the PC version. Called 12 times in Xillia, 9 times in Xillia 2.

1. `target` (int): target; one of [VARIABLE_SET](#constants-of-variable_set)
2. `variable_name` (text): variable name
3. `value` (int): new value
4. `arg4` (int): unknown; often 1, 0

### set_menu_variable_string

`set_menu_variable_string(arg1, arg2, arg3, arg4)`

No. 606. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown; often 0
2. `arg2` (text): unknown
3. `arg3` (address): unknown
4. `arg4` (int): unknown; often 1

### begin_menu_variable_set

`begin_menu_variable_set(target, format, arg3)`

No. 607. Does nothing in the PC version. Called 10 times in Xillia, 9 times in Xillia 2.

1. `target` (int): target; one of [VARIABLE_SET](#constants-of-variable_set)
2. `format` (text): text with printf placeholders such as %d and %s (guess)
3. `arg3` (int): unknown; often 1, 0

### end_menu_variable_set

`end_menu_variable_set(target)`

No. 608. Does nothing in the PC version. Called 10 times in Xillia, 9 times in Xillia 2.

1. `target` (int): target; one of [VARIABLE_SET](#constants-of-variable_set)

### get_velocity

`get_velocity(id, velocity)`

No. 609. Returns `float`. Called 1,040 times in Xillia, 338 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `velocity` (address): velocity, filled in by the function; often 0

### btl_ai_search_safety_pos

`btl_ai_search_safety_pos(unit, pos)`

No. 610. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `pos` (address): address of a position (x, y, z), filled in by the function

### set_menu_widget_primitive_texture

`set_menu_widget_primitive_texture(widget, texture_name)`

No. 611. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget
2. `texture_name` (address): texture name

### set_menu_widget_primitive_maker_param_i

`set_menu_widget_primitive_maker_param_i(widget, param, value)`

No. 614. Does nothing in the PC version. Called 6 times in Xillia, 6 times in Xillia 2.

1. `widget` (int): widget
2. `param` (int): number of the setting; one of [MAKER_I](#constants-of-maker_i)
3. `value` (int): depends on argument 2

### set_menu_widget_primitive_maker_param_f

`set_menu_widget_primitive_maker_param_f(widget, param, value)`

No. 616. Does nothing in the PC version. Called 68 times in Xillia, 68 times in Xillia 2.

1. `widget` (int): widget
2. `param` (int): number of the setting; one of [MAKER_F](#constants-of-maker_f)
3. `value` (float): depends on argument 2

### alloc_menu_memory

`alloc_menu_memory(arg1, arg2, arg3)`

No. 617. Does nothing in the PC version. Called 37 times in Xillia, 42 times in Xillia 2.

1. `arg1` (int): unknown; often 1, 0
2. `arg2` (int): unknown
3. `arg3` (int): unknown; often 0

### free_menu_memory

`free_menu_memory(arg1, format)`

No. 618. Does nothing in the PC version. Called 37 times in Xillia, 42 times in Xillia 2.

1. `arg1` (int): unknown; often 1, 0
2. `format` (text): text with printf placeholders such as %d and %s (guess)

### get_player_magic_arts_count

`get_player_magic_arts_count(chara_id, arts)`

No. 619. Returns `int`: use count. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### set_player_magic_arts_count

`set_player_magic_arts_count(chara_id, arts, use_count)`

No. 620. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)
3. `use_count` (int): use count

### get_player_magic_arts_enable

`get_player_magic_arts_enable(chara_id, arts)`

No. 621. Returns `int`: is enabled. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### set_player_magic_arts_enable

`set_player_magic_arts_enable(chara_id, arts, enable)`

No. 622. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)
3. `enable` (int): 1 on, 0 off

### btl_interface_action_button_create_3d

`btl_interface_action_button_create_3d(arg1, button, button_type, pos)`

No. 624. Returns `int`: action button. Called 26 times in Xillia, 26 times in Xillia 2.

1. `arg1` (int): unknown
2. `button` (int): button; one of [BUTTON](#constants-of-button)
3. `button_type` (int): button type; one of [ACTION_BUTTON](#constants-of-action_button)
4. `pos` (address): address of a position (x, y, z)

### btl_interface_action_button_destroy

`btl_interface_action_button_destroy(action_button)`

No. 625. Called 58 times in Xillia, 58 times in Xillia 2.

1. `action_button` (int): action button

### btl_interface_action_button_is_exist

`btl_interface_action_button_is_exist(action_button)`

No. 626. Called 68 times in Xillia, 68 times in Xillia 2.

1. `action_button` (int): action button

### gamepad_get_on

`gamepad_get_on(arg1)`

No. 631. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown

### get_player_magic_arts_learn

`get_player_magic_arts_learn(chara_id, arts)`

No. 635. Returns `int`: is learned. Called 17 times in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### destroy_thread_all

`destroy_thread_all()`

No. 636. Called 76 times in Xillia, 59 times in Xillia 2.

### btl_get_magic_arts_effect

`btl_get_magic_arts_effect(arts)`

No. 638. Returns `int`: number of the effect, one of [EFFECT_LABEL](#constants-of-effect_label). Called 304 times in Xillia, 177 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### find_item_id_by_name_label

`find_item_id_by_name_label(arg1)`

No. 639. Returns `u32`. Called 12 times in Xillia, 4 times in Xillia 2.

1. `arg1` (address): unknown

### get_menu_list_data_from_index

`get_menu_list_data_from_index(arg1, arg2, arg3)`

No. 641. Does nothing in the PC version. Called 4 times in Xillia, 6 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (address): unknown

### get_menu_list_index_from_data

`get_menu_list_index_from_data(arg1, arg2, arg3)`

No. 642. Does nothing in the PC version. Called 6 times in Xillia, 8 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (address): unknown

### set_player_strategy

`set_player_strategy(chara_id, kind, strategy)`

No. 643. Does nothing in the PC version. Called once in Xillia, 2 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `kind` (int): kind; one of [STRATEGY_KIND](#constants-of-strategy_kind)
3. `strategy` (int): strategy; one of [STRATEGY](#constants-of-strategy)

### get_player_strategy

`get_player_strategy(chara_id, kind)`

No. 644. Returns `int`: strategy. Does nothing in the PC version. Called 8 times in Xillia, 10 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `kind` (int): kind; one of [STRATEGY_KIND](#constants-of-strategy_kind)

### get_menu_strategy_data_paramater_i

`get_menu_strategy_data_paramater_i(strategy, param)`

No. 645. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `strategy` (int): strategy; one of [STRATEGY](#constants-of-strategy)
2. `param` (int): number of the setting; one of [MENU_STRATEGY](#constants-of-menu_strategy)

### get_menu_strategy_data_paramater_s

`get_menu_strategy_data_paramater_s(strategy, param)`

No. 646. Returns `char *`: depends on argument 2. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

1. `strategy` (int): strategy; one of [STRATEGY](#constants-of-strategy)
2. `param` (int): number of the setting; one of [MENU_STRATEGY](#constants-of-menu_strategy)

### move_dir_no_motion

`move_dir_no_motion(id, dir, frames)`

No. 647. Called 800 times in Xillia, 202 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `dir` (int): direction
3. `frames` (int): duration in frames

### get_map_list_collect

`get_map_list_collect()`

No. 648. Returns `void *`. Does nothing in the PC version. Called 6 times in Xillia, 4 times in Xillia 2.

### get_event_link_list_collect

`get_event_link_list_collect()`

No. 649. Returns `void *`. Does nothing in the PC version. Called 4 times in Xillia, 2 times in Xillia 2.

### set_debug_info

`set_debug_info(arg1)`

No. 650. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown

### set_debug_camera

`set_debug_camera(arg1)`

No. 651. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown

### set_debug_checker

`set_debug_checker(arg1)`

No. 652. Does nothing in the PC version. Called 4 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 1

### detach_file

`detach_file(id, file_name)`

No. 653. Called 108 times in Xillia, 132 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `file_name` (text): name of the file

### set_user_matrix

`set_user_matrix(id, mtx)`

No. 655. Called 48 times in Xillia, 150 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `mtx` (address): address of a 4x4 matrix (guess)

### set_quake_fadein

`set_quake_fadein(frames)`

No. 656. Called 72 times in Xillia, 26 times in Xillia 2.

1. `frames` (float): duration in frames

### set_quake_fadeout

`set_quake_fadeout(frames)`

No. 657. Called 72 times in Xillia, 26 times in Xillia 2.

1. `frames` (float): duration in frames

### set_menu_widget_visibility_always_with_children

`set_menu_widget_visibility_always_with_children(widget, transform_name, visible)`

No. 658. Does nothing in the PC version. Called 11 times in Xillia, 13 times in Xillia 2.

1. `widget` (int): widget
2. `transform_name` (text): transform name
3. `visible` (int): visible

### btl_effect_get_matrix_abstract

`btl_effect_get_matrix_abstract(pos, rot, scale, mtx)`

No. 659. Called 56 times in Xillia, 44 times in Xillia 2.

1. `pos` (address): address of a position (x, y, z) (guess)
2. `rot` (address): address of a rotation (x, y, z) (guess); often 0
3. `scale` (address): address of a size (x, y, z) (guess); often 0
4. `mtx` (address): address of a 4x4 matrix (guess)

### change_menu_control_focus_delay

`change_menu_control_focus_delay(control, frames)`

No. 660. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `control` (int): control
2. `frames` (float): duration in frames

### kill_menu_control_focus_delay

`kill_menu_control_focus_delay(frames)`

No. 662. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `frames` (float): duration in frames

### is_complete_message_window_display

`is_complete_message_window_display()`

No. 663. Called 38 times in Xillia, 78 times in Xillia 2.

### btl_interface_magicarts_name_02_disp

`btl_interface_magicarts_name_02_disp()`

No. 664. Called 80 times in Xillia, 150 times in Xillia 2.

### btl_interface_information_disp

`btl_interface_information_disp(text, kind, icon)`

No. 665. Called 398 times in Xillia, 451 times in Xillia 2.

1. `text` (text): text
2. `kind` (int): kind; one of [INFORMATION_KIND](#constants-of-information_kind)
3. `icon` (int): icon; one of [INFORMATION_ICON](#constants-of-information_icon)

### prefetch_menu_file_pack

`prefetch_menu_file_pack(arg1)`

No. 668. Does nothing in the PC version. Called once in Xillia, 2 times in Xillia 2.

1. `arg1` (text): unknown

### set_gadget_update_model_interval

`set_gadget_update_model_interval(id, arg2)`

No. 670. Does nothing in the PC version. Called 5 times in Xillia, 5 times in Xillia 2.

1. `id` (type unknown): character or object (gadget) by its number (guess)
2. `arg2` (int): unknown

### matrix_abstract

`matrix_abstract(mtx, pos, rot, scale)`

No. 671. Called 719 times in Xillia, 274 times in Xillia 2.

1. `mtx` (address of `Matrix`): 4x4 matrix; often 0
2. `pos` (address of `Vec3`): position (x, y, z), filled in by the function; often 0
3. `rot` (address of `Vec3`): rotation (x, y, z), filled in by the function; often 0
4. `scale` (address of `Vec3`): size (x, y, z), filled in by the function

### btl_init_slave_combination_attack

`btl_init_slave_combination_attack(unit)`

No. 672. Called 184 times in Xillia, 228 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### get_gadget_draw_priority

`get_gadget_draw_priority(id)`

No. 673. Returns `u32`: order of drawing. Called 548 times in Xillia, 265 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_gadget_draw_priority

`set_gadget_draw_priority(id, draw_priority)`

No. 674. Called 594 times in Xillia, 278 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `draw_priority` (int): order of drawing; often 0x37ffff9c, 0

### get_gadget_work_priority

`get_gadget_work_priority(id)`

No. 675. Returns `u32`: order of processing. Called 228 times in Xillia, 93 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_gadget_work_priority

`set_gadget_work_priority(id, work_priority)`

No. 676. Called 228 times in Xillia, 93 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `work_priority` (type unknown): order of processing

### connect_gadget

`connect_gadget(id, parent_id)`

No. 677. Called 228 times in Xillia, 93 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `parent_id` (int): character or object it is attached to; one of [CHARA](#constants-of-chara)

### disconnect_gadget

`disconnect_gadget(id, parent_id)`

No. 678. Called 84 times in Xillia, 32 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `parent_id` (int): character or object it is attached to; one of [CHARA](#constants-of-chara)

### set_menu_widget_motion_once

`set_menu_widget_motion_once(widget, motion_name)`

No. 679. Does nothing in the PC version. Called 21 times in Xillia, 26 times in Xillia 2.

1. `widget` (int): widget
2. `motion_name` (address): name of the motion

### set_menu_environment_pack_color

`set_menu_environment_pack_color(param, value)`

No. 681. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_ENV_COLOR](#constants-of-menu_env_color)
2. `value` (address): depends on argument 1

### btl_is_magic_arts_divergence

`btl_is_magic_arts_divergence(arts)`

No. 682. Called 228 times in Xillia, 177 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### get_item_data_paramater_a

`get_item_data_paramater_a(item_id, param, values, count)`

No. 683. Does nothing in the PC version. Called 14 times in Xillia, 22 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `param` (int): number of the setting; one of [ITEM_DATA](#constants-of-item_data)
3. `values` (address): values, filled in by the function
4. `count` (int): number of entries; often 10, 8, 4

### btl_get_magic_arts_range

`btl_get_magic_arts_range(arts)`

No. 684. Returns `float`: distance up to which is searched. Called 76 times in Xillia, 59 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### music_play

`music_play(music_name, volume, frames)`

No. 685. Called 412 times in Xillia, 200 times in Xillia 2.

1. `music_name` (text): name of the music
2. `volume` (float): volume
3. `frames` (int): duration in frames; often 60, 0, 30

### add_player_status_i

`add_player_status_i(chara_id, status, added)`

No. 686. Called 23 times in Xillia, 33 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)
3. `added` (int): added; often 1

### cure_player_condition

`cure_player_condition(chara_id, condition)`

No. 687. Called 26 times in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `condition` (int): condition; one of [PLAYER_CONDITION](#constants-of-player_condition)

### btl_is_condition

`btl_is_condition(unit, condition)`

No. 688. Called 650 times in Xillia, 1,246 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `condition` (int): condition; one of [CONDITION](#constants-of-condition)

### music_stop

`music_stop(frames)`

No. 689. Called 372 times in Xillia, 187 times in Xillia 2.

1. `frames` (int): duration in frames (guess); often 120, 10

### update_player_status

`update_player_status(chara_id)`

No. 690. Does nothing in the PC version. Called 17 times in Xillia, 22 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### is_menu_widget_exist_transform

`is_menu_widget_exist_transform(widget, transform_name)`

No. 691. Does nothing in the PC version. Called once in Xillia, 2 times in Xillia 2.

1. `widget` (int): widget
2. `transform_name` (address): transform name

### btl_get_exchange_state

`btl_get_exchange_state()`

No. 693. Called 52 times in Xillia, 11 times in Xillia 2.

### btl_ai_emergency_attack

`btl_ai_emergency_attack(unit, arts)`

No. 694. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_term_slave_combination_attack

`btl_term_slave_combination_attack(unit)`

No. 695. Called 186 times in Xillia, 237 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### get_menu_widget_parts_animation_time

`get_menu_widget_parts_animation_time(arg1, arg2)`

No. 696. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### set_menu_widget_parts_animation_time

`set_menu_widget_parts_animation_time(arg1, arg2, arg3)`

No. 697. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (float): unknown

### set_player_magic_arts_learn

`set_player_magic_arts_learn(chara_id, arts, learned)`

No. 701. Called 16 times in Xillia.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)
3. `learned` (int): learned (1 yes, 0 no); often 0, 1

### set_system_window_fix_size

`set_system_window_fix_size(arg1, arg2)`

No. 703. Does nothing in the PC version. Called 42 times in Xillia, 45 times in Xillia 2.

1. `arg1` (float): unknown
2. `arg2` (float): unknown

### close_system_window

`close_system_window(frames)`

No. 704. Called 73 times in Xillia, 58 times in Xillia 2.

1. `frames` (float): duration in frames

### disable_encount_symbol

`disable_encount_symbol()`

No. 705. Called 1,698 times in Xillia, 536 times in Xillia 2.

### enable_encount_symbol

`enable_encount_symbol()`

No. 706. Called 52 times in Xillia, 4 times in Xillia 2.

### system_window_ex

`system_window_ex(message, string, window_flag, cursor_index, frame)`

No. 707. Called 34 times in Xillia, 15 times in Xillia 2.

1. `message` (int): text or number of the message
2. `string` (int): string (guess); often 0
3. `window_flag` (int): flags for the look and buttons of the window
4. `cursor_index` (int): choice the cursor starts on; often 0
5. `frame` (float): frame

### get_skill_data_paramater_i

`get_skill_data_paramater_i(skill, param)`

No. 709. Returns `int`: depends on argument 2. Called 15 times in Xillia, 20 times in Xillia 2.

1. `skill` (int): skill; one of [SKILL](#constants-of-skill)
2. `param` (int): number of the setting; one of [SKILL_DATA](#constants-of-skill_data)

### get_skill_data_paramater_s

`get_skill_data_paramater_s(skill, param)`

No. 710. Returns `char *`: depends on argument 2. Called 8 times in Xillia, 12 times in Xillia 2.

1. `skill` (int): skill; one of [SKILL](#constants-of-skill)
2. `param` (int): number of the setting; one of [SKILL_DATA](#constants-of-skill_data)

### btl_ai_create_link

`btl_ai_create_link(unit, link_partner)`

No. 711. Called 80 times in Xillia, 61 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `link_partner` (int): link partner; one of [SELF](#constants-of-self)

### begin_menu_growth_scene

`begin_menu_growth_scene(arg1)`

No. 712. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (address): unknown

### end_menu_growth_scene

`end_menu_growth_scene()`

No. 713. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### update_menu_growth_scene

`update_menu_growth_scene()`

No. 714. Does nothing in the PC version. Called once in Xillia.

### command_menu_growth_scene

`command_menu_growth_scene(growth_command)`

No. 715. Does nothing in the PC version. Called 16 times in Xillia, 16 times in Xillia 2.

1. `growth_command` (address of `SMenuGrowthCommand`): growth command

### get_menu_growth_scene_param_i

`get_menu_growth_scene_param_i(param)`

No. 716. Returns `int`: depends on argument 1. Does nothing in the PC version. Called 6 times in Xillia, 6 times in Xillia 2.

1. `param` (int): number of the setting; one of [GROWTH_I](#constants-of-growth_i)

### set_menu_growth_scene_param_i

`set_menu_growth_scene_param_i(param, value)`

No. 717. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `param` (int): number of the setting; one of [GROWTH_I](#constants-of-growth_i)
2. `value` (int): depends on argument 1

### get_menu_growth_scene_param_f

`get_menu_growth_scene_param_f(param)`

No. 718. Returns `float`: depends on argument 1. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `param` (int): number of the setting; one of [GROWTH_F](#constants-of-growth_f)

### set_menu_growth_scene_param_f

`set_menu_growth_scene_param_f(param, value)`

No. 719. Does nothing in the PC version. Called 13 times in Xillia, 13 times in Xillia 2.

1. `param` (int): number of the setting; one of [GROWTH_F](#constants-of-growth_f)
2. `value` (float): depends on argument 1

### btl_ai_release_link

`btl_ai_release_link(unit)`

No. 720. Called 152 times in Xillia, 121 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_ai_select_link_partner

`btl_ai_select_link_partner(unit)`

No. 721. Returns `int`: link partner. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### voice_is_all_stop

`voice_is_all_stop()`

No. 724. Called 46 times in Xillia.

### btl_set_limited_target

`btl_set_limited_target(unit, enable, target_unit)`

No. 725. Called 18 times in Xillia, 12 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `enable` (int): 1 on, 0 off; often 1
3. `target_unit` (int): unit in the battle that is the target; one of [SELF](#constants-of-self)

### btl_set_knock_back_datum

`btl_set_knock_back_datum(unit, enable, target_unit)`

No. 726. Called 32 times in Xillia, 25 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `enable` (int): 1 on, 0 off; often 1
3. `target_unit` (int): unit in the battle that is the target; one of [SELF](#constants-of-self)

### get_growth_power_data_paramater_i

`get_growth_power_data_paramater_i(arg1, arg2, type_in_id, arg4)`

No. 727. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `type_in_id` (int): type in id (guess)
4. `arg4` (int): unknown

### get_growth_learn_data_paramater_i

`get_growth_learn_data_paramater_i(chara_id, arg2, plane_id, param)`

No. 728. Returns `int`: depends on argument 4. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arg2` (type unknown): unknown
3. `plane_id` (int): plane id (guess)
4. `param` (int): number of the setting; one of [GROWTH_LEARN](#constants-of-growth_learn)

### get_growth_model_data_from_node_i

`get_growth_model_data_from_node_i(node_id, param)`

No. 729. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 4 times in Xillia, 4 times in Xillia 2.

1. `node_id` (int): node id
2. `param` (int): number of the setting; one of [GROWTH_NODE_I](#constants-of-growth_node_i)

### attach_menu_control_list_adapter_with_argument

`attach_menu_control_list_adapter_with_argument(control, adapter, adapter_argument)`

No. 735. Does nothing in the PC version. Called 13 times in Xillia, 18 times in Xillia 2.

1. `control` (int): control
2. `adapter` (int): adapter
3. `adapter_argument` (address): adapter argument

### is_growth_status_release_flag

`is_growth_status_release_flag(chara_id, orb_sheet, kind, id)`

No. 736. Returns `int`: is released. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `orb_sheet` (int): Lilium Orb sheet
3. `kind` (int): kind; one of [GROWTH_RELEASE](#constants-of-growth_release)
4. `id` (int): character or object (gadget) by its number

### get_growth_status_orb_param_i

`get_growth_status_orb_param_i(chara_id, orb_sheet, param)`

No. 738. Returns `int`: depends on argument 3. Called 9 times in Xillia, 2 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `orb_sheet` (int): Lilium Orb sheet
3. `param` (int): number of the setting; one of [GROWTH_ORB_I](#constants-of-growth_orb_i)

### is_growth_status_releasable_node

`is_growth_status_releasable_node(chara_id, orb_sheet, node_id)`

No. 740. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `orb_sheet` (int): Lilium Orb sheet
3. `node_id` (int): node id

### set_player_strongest_equipment

`set_player_strongest_equipment(arg1)`

No. 741. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown

### set_footprint_def

`set_footprint_def(filename)`

No. 742. Called 10 times in Xillia, 4 times in Xillia 2.

1. `filename` (text): filename

### get_auto_item_data_paramater_s

`get_auto_item_data_paramater_s(auto_item_id, param)`

No. 744. Returns `char *`: depends on argument 2. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `auto_item_id` (int): auto item id; one of [AUTO_ITEM](#constants-of-auto_item)
2. `param` (int): number of the setting; one of [AUTO_ITEM_DATA](#constants-of-auto_item_data)

### get_auto_item_slot_paramater_i

`get_auto_item_slot_paramater_i(page, slot, param)`

No. 745. Returns `int`: depends on argument 3. Does nothing in the PC version. Called 4 times in Xillia, 4 times in Xillia 2.

1. `page` (int): page
2. `slot` (int): slot
3. `param` (int): number of the setting; one of [AUTO_ITEM_SLOT](#constants-of-auto_item_slot)

### btl_interface_item_steal_disp

`btl_interface_item_steal_disp(item_id, arg2, [arg3])`

No. 746. Called 2 times in Xillia, once in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `arg2` (type unknown): unknown
3. `arg3` (int): unknown; optional

### set_auto_item_slot_paramater_i

`set_auto_item_slot_paramater_i(page, slot, param, value)`

No. 747. Does nothing in the PC version. Called 28 times in Xillia, 12 times in Xillia 2.

1. `page` (int): page; often 0
2. `slot` (int): slot; often 0, 1, 2
3. `param` (int): number of the setting; one of [AUTO_ITEM_SLOT](#constants-of-auto_item_slot)
4. `value` (int): depends on argument 3; often 1, 2, 13, 3, 4

### get_current_map_id

`get_current_map_id()`

No. 748. Returns `int`: map id. Called 52 times in Xillia, 584 times in Xillia 2.

### get_npc_hitback

`get_npc_hitback(id, arg2, arg3)`

No. 749. Called 18 times in Xillia, 9 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (address): unknown
3. `arg3` (address): unknown

### get_conversation_target

`get_conversation_target()`

No. 750. Called 18 times in Xillia, 9 times in Xillia 2.

### message_window_voice_only

`message_window_voice_only(message_id)`

No. 751. Called 2,606 times in Xillia, 1,069 times in Xillia 2.

1. `message_id` (text): text or number of the message

### message_window_message_only

`message_window_message_only(message_id)`

No. 752. Called 1,268 times in Xillia, 392 times in Xillia 2.

1. `message_id` (text): text or number of the message

### recovery_all_party

`recovery_all_party()`

No. 753. Called 154 times in Xillia, 255 times in Xillia 2.

### recovery_all

`recovery_all(chara_id)`

No. 754. Called 12 times in Xillia, 21 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### get_player_fixed_status_i

`get_player_fixed_status_i(status)`

No. 755. Returns `int`: depends on argument 1. Does nothing in the PC version. Called 9 times in Xillia, 6 times in Xillia 2.

1. `status` (int): number of the status value; one of [FIXED_STATUS](#constants-of-fixed_status)

### get_player_fixed_status_f

`get_player_fixed_status_f(status)`

No. 756. Returns `int`: depends on argument 1. Called 4 times in Xillia, 2 times in Xillia 2.

1. `status` (int): number of the status value; one of [FIXED_STATUS](#constants-of-fixed_status)

### get_gald

`get_gald()`

No. 757. Returns `u32`: money. Called 44 times in Xillia, 47 times in Xillia 2.

### set_gald

`set_gald(gald)`

No. 758. Called 2 times in Xillia 2.

1. `gald` (int): money

### add_gald

`add_gald(added_gald)`

No. 759. Called 23 times in Xillia, 26 times in Xillia 2.

1. `added_gald` (int): added gald; often 1000, 100, 500

### new_menu_gadget

`new_menu_gadget(create_data)`

No. 760. Returns `int`: gadget. Does nothing in the PC version. Called 4 times in Xillia, 6 times in Xillia 2.

1. `create_data` (address): create data

### delete_menu_gadget

`delete_menu_gadget(gadget)`

No. 761. Does nothing in the PC version. Called 3 times in Xillia, 5 times in Xillia 2.

1. `gadget` (int): gadget

### is_menu_gadget

`is_menu_gadget(gadget)`

No. 762. Does nothing in the PC version. Called 2 times in Xillia, 4 times in Xillia 2.

1. `gadget` (type unknown): gadget

### acquire_debug_all_growth_status

`acquire_debug_all_growth_status(arg1)`

No. 764. Does nothing in the PC version. Called 2 times in Xillia.

1. `arg1` (int): unknown

### forget_debug_all_growth_status

`forget_debug_all_growth_status(arg1)`

No. 765. Does nothing in the PC version. Called 4 times in Xillia.

1. `arg1` (int): unknown

### set_debug_player_all_magic_arts_learn

`set_debug_player_all_magic_arts_learn(arg1, arg2)`

No. 766. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 1

### start_chat

`start_chat()`

No. 767. Called 1,338 times in Xillia, 677 times in Xillia 2.

### end_chat

`end_chat()`

No. 768. Called 1,338 times in Xillia, 677 times in Xillia 2.

### announce_chat_status

`announce_chat_status(arg1, id, [motion])`

No. 769. Called 1,000 times in Xillia, 352 times in Xillia 2.

1. `arg1` (text): unknown
2. `id` (int): character or object (gadget) by its number
3. `motion` (text): motion; optional

### get_chat_parameter

`get_chat_parameter(model_name, arg2, index, [max])`

No. 770. Called 1,034 times in Xillia, 381 times in Xillia 2.

1. `model_name` (int): name of the model (guess)
2. `arg2` (text): unknown
3. `index` (int): index
4. `max` (int): highest value; optional

### chat_message

`chat_message(text)`

No. 771. Called 1,338 times in Xillia, 677 times in Xillia 2.

1. `text` (text): text

### fade_menu_gadget_scene

`fade_menu_gadget_scene(arg1, arg2, arg3)`

No. 772. Does nothing in the PC version. Called 4 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 1, 2
3. `arg3` (float): unknown

### fade_menu_gadget_scene_by_define

`fade_menu_gadget_scene_by_define(gadget, fade_name)`

No. 775. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `gadget` (int): gadget
2. `fade_name` (text): fade name

### play_menu_se

`play_menu_se(se_data)`

No. 776. Does nothing in the PC version. Called 23 times in Xillia, 29 times in Xillia 2.

1. `se_data` (address of `SMenuPlaySEData`): se data

### get_player_skill_enable

`get_player_skill_enable(chara_id, skill)`

No. 777. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `skill` (int): skill; one of [SKILL](#constants-of-skill)

### set_player_skill_enable

`set_player_skill_enable(chara_id, skill, enable)`

No. 778. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `skill` (int): skill; one of [SKILL](#constants-of-skill)
3. `enable` (int): 1 on, 0 off; often 0

### get_player_skill_learn

`get_player_skill_learn(chara_id, skill)`

No. 779. Does nothing in the PC version. Called once in Xillia.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `skill` (int): skill; one of [SKILL](#constants-of-skill)

### set_player_skill_learn

`set_player_skill_learn(chara_id, skill, learned)`

No. 780. Called 4 times in Xillia.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `skill` (int): skill; one of [SKILL](#constants-of-skill)
3. `learned` (int): learned (1 yes, 0 no); often 0

### set_player_skill_recommend

`set_player_skill_recommend(arg1, arg2)`

No. 781. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown

### set_debug_player_all_skill_learn

`set_debug_player_all_skill_learn(arg1, arg2)`

No. 782. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 1

### btl_get_unit_sq_distance

`btl_get_unit_sq_distance(unit, target_unit, origin)`

No. 783. Returns `float`: sq distance. Called 384 times in Xillia, 301 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `target_unit` (int): unit in the battle that is the target; one of [SELF](#constants-of-self)
3. `origin` (int): origin (1 yes, 0 no); often 0, 1

### btl_get_priority_unit

`btl_get_priority_unit()`

No. 784. Returns `int`: priority unit. Called 164 times in Xillia, 125 times in Xillia 2.

### get_growth_model_data_from_skill_node_i

`get_growth_model_data_from_skill_node_i(skill_node_id, param)`

No. 785. Returns `int`: depends on argument 2. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `skill_node_id` (type unknown): skill node id
2. `param` (int): number of the setting; one of [GROWTH_SKILL_NODE_I](#constants-of-growth_skill_node_i)

### get_next_party_id

`get_next_party_id(chara_id)`

No. 788. Returns `int`: character. Does nothing in the PC version. Called 3 times in Xillia, 4 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### get_previous_party_id

`get_previous_party_id(chara_id)`

No. 789. Returns `int`: character. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### get_growth_status_next_enable_orb_sheet

`get_growth_status_next_enable_orb_sheet(chara_id, orb_sheet)`

No. 790. Returns `int`: Lilium Orb sheet. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `orb_sheet` (int): Lilium Orb sheet

### btl_camera_set_fix_fov

`btl_camera_set_fix_fov(fov)`

No. 792. Called 132 times in Xillia, 94 times in Xillia 2.

1. `fov` (float): field of view of the camera

### follow_tipo

`follow_tipo(pos, rot, arg3, dir, rate, arg6, turn_spd)`

No. 793. Called 38 times in Xillia.

1. `pos` (address): address of a position (x, y, z) (guess)
2. `rot` (address): address of a rotation (x, y, z) (guess)
3. `arg3` (address): unknown
4. `dir` (float): direction
5. `rate` (float): factor
6. `arg6` (float): unknown
7. `turn_spd` (float): turn spd

### get_event_list_data_parameter_i

`get_event_list_data_parameter_i(event_list_id, param, arg3)`

No. 794. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 10 times in Xillia, 23 times in Xillia 2.

1. `event_list_id` (int): event list id; one of [EVENT_LIST](#constants-of-event_list)
2. `param` (int): number of the setting; one of [EVENT_LIST_DATA](#constants-of-event_list_data)
3. `arg3` (int): unknown; often 0

### get_event_list_data_parameter_s

`get_event_list_data_parameter_s(event_list_id, param, arg3)`

No. 795. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 3 times in Xillia, 5 times in Xillia 2.

1. `event_list_id` (int): event list id; one of [EVENT_LIST](#constants-of-event_list)
2. `param` (int): number of the setting; one of [EVENT_LIST_DATA](#constants-of-event_list_data)
3. `arg3` (int): unknown; often 0

### btl_set_overwrite_element

`btl_set_overwrite_element(unit, enable, element)`

No. 796. Called 18 times in Xillia, 26 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `enable` (int): 1 on, 0 off; often 1
3. `element` (int): element; one of [ELEMENT](#constants-of-element)

### btl_get_pos_sq_distance

`btl_get_pos_sq_distance(unit, pos)`

No. 797. Returns `float`: sq distance. Called 2 times in Xillia.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `pos` (address): address of a position (x, y, z)

### is_end_npc_layout

`is_end_npc_layout()`

No. 798. Does nothing in the PC version. Called 10 times in Xillia, 7 times in Xillia 2.

### btl_clear_at_history

`btl_clear_at_history(unit)`

No. 799. Called 3 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### get_current_thread

`get_current_thread()`

No. 800. Called 2 times in Xillia, once in Xillia 2.

### delete_encount_symbol

`delete_encount_symbol(id)`

No. 802. Called 6 times in Xillia, once in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### delete_scope

`delete_scope(scope_name)`

No. 803. Called 24 times in Xillia, 17 times in Xillia 2.

1. `scope_name` (address): name of the trigger area

### set_menu_camera_f

`set_menu_camera_f(param, value)`

No. 805. Does nothing in the PC version. Called 29 times in Xillia, 47 times in Xillia 2.

1. `param` (int): number of the setting; one of [MENU_CAMERA](#constants-of-menu_camera)
2. `value` (float): depends on argument 1

### set_environment_terrain_replace_word

`set_environment_terrain_replace_word(from, to)`

No. 807. Called 8 times in Xillia, 12 times in Xillia 2.

1. `from` (int): address of a camera position; often 70
2. `to` (int): to; often 82, 65, 66, 83

### set_player_condition

`set_player_condition(chara_id, condition, arg3)`

No. 809. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `condition` (int): condition; one of [PLAYER_CONDITION](#constants-of-player_condition)
3. `arg3` (int): unknown

### set_message_window_position

`set_message_window_position(arg1)`

No. 810. Called 20 times in Xillia, 10 times in Xillia 2.

1. `arg1` (address): unknown

### btl_get_magic_arts_count

`btl_get_magic_arts_count(unit, arts)`

No. 811. Returns `int`: use count. Called 48 times in Xillia, 77 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### is_debug_camera

`is_debug_camera()`

No. 812. Does nothing in the PC version. Called 4 times in Xillia, 2 times in Xillia 2.

### unused_816

`unused_816(arg1, arg2)`

No. 816. Called once in Xillia.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 1

### unused_817

`unused_817(arg1)`

No. 817. Called once in Xillia.

1. `arg1` (int): unknown

### voice_all_stop

`voice_all_stop()`

No. 819. Called 1,376 times in Xillia, 680 times in Xillia 2.

### btl_is_magic_arts_learn

`btl_is_magic_arts_learn(unit, arts)`

No. 821. Called 160 times in Xillia, 118 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_is_magic_arts_enable

`btl_is_magic_arts_enable(unit, arts)`

No. 822. Called 154 times in Xillia, 118 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_set_global_speed

`btl_set_global_speed(speed, frames)`

No. 823. Called 70 times in Xillia, 60 times in Xillia 2.

1. `speed` (float): speed
2. `frames` (float): duration in frames

### btl_cancel_global_speed

`btl_cancel_global_speed(id)`

No. 824. Called once in Xillia 2.

1. `id` (int): character or object (gadget) by its number

### get_key_profile

`get_key_profile(arg1, arg2)`

No. 825. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown

### set_message_window_render_priority

`set_message_window_render_priority(priority)`

No. 827. Called 1,422 times in Xillia, 470 times in Xillia 2.

1. `priority` (int): priority; one of [MESSAGE_WINDOW_PRIORITY](#constants-of-message_window_priority)

### set_key_profile

`set_key_profile(arg1, arg2, arg3)`

No. 829. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown
3. `arg3` (type unknown): unknown

### is_open_message_window_bg

`is_open_message_window_bg()`

No. 830. Called 1,517 times in Xillia, 875 times in Xillia 2.

### get_menu_unit_status_data_paramater_i

`get_menu_unit_status_data_paramater_i(unit_id, param, arg3)`

No. 831. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 13 times in Xillia, 21 times in Xillia 2.

1. `unit_id` (int): unit in the battle; one of [UNIT_ID](#constants-of-unit_id)
2. `param` (int): number of the setting; one of [MENU_UNIT](#constants-of-menu_unit)
3. `arg3` (type unknown): unknown

### get_menu_unit_status_data_paramater_s

`get_menu_unit_status_data_paramater_s(unit_id, param, arg3)`

No. 832. Returns `char *`: depends on argument 2. Does nothing in the PC version. Called 10 times in Xillia, 12 times in Xillia 2.

1. `unit_id` (int): unit in the battle; one of [UNIT_ID](#constants-of-unit_id)
2. `param` (int): number of the setting; one of [MENU_UNIT](#constants-of-menu_unit)
3. `arg3` (int): unknown; often 0

### collect_menu_item_drop_unit_status_id

`collect_menu_item_drop_unit_status_id(arg1, arg2, arg3)`

No. 833. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown
3. `arg3` (int): unknown; often 4

### collect_menu_item_steal_unit_status_id

`collect_menu_item_steal_unit_status_id(arg1, arg2, arg3)`

No. 834. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown
3. `arg3` (int): unknown; often 4

### get_battle_book_data_parameter_i

`get_battle_book_data_parameter_i(battle_book_id, param, arg3)`

No. 835. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 7 times in Xillia, 6 times in Xillia 2.

1. `battle_book_id` (int): battle book id; one of [BATTLE_BOOK](#constants-of-battle_book)
2. `param` (int): number of the setting; one of [BATTLE_BOOK_DATA](#constants-of-battle_book_data)
3. `arg3` (int): unknown; often 0

### get_battle_book_data_parameter_s

`get_battle_book_data_parameter_s(battle_book_id, param, arg3)`

No. 836. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 4 times in Xillia, 3 times in Xillia 2.

1. `battle_book_id` (int): battle book id; one of [BATTLE_BOOK](#constants-of-battle_book)
2. `param` (int): number of the setting; one of [BATTLE_BOOK_DATA](#constants-of-battle_book_data)
3. `arg3` (int): unknown; often 0

### get_battle_book_data_line_text

`get_battle_book_data_line_text(battle_book_id, line, text, size)`

No. 837. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `battle_book_id` (int): battle book id; one of [BATTLE_BOOK](#constants-of-battle_book)
2. `line` (type unknown): line
3. `text` (address): text, filled in by the function
4. `size` (int): size in bytes; often 256

### message_window_ex

`message_window_ex(talk_character, message, window_flag, frame)`

No. 838. Called 60 times in Xillia, 90 times in Xillia 2.

1. `talk_character` (int): talk character; often 0
2. `message` (int): text or number of the message
3. `window_flag` (int): flags for the look and buttons of the window; often 10129, 1793, 0
4. `frame` (float): frame

### get_shop_build_parameter_i

`get_shop_build_parameter_i(category, param, arg3)`

No. 839. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 13 times in Xillia, 7 times in Xillia 2.

1. `category` (int): category; one of [SHOP_BUILD](#constants-of-shop_build)
2. `param` (int): number of the setting; one of [SHOP_BUILD_PARAM](#constants-of-shop_build_param)
3. `arg3` (int): unknown; often 0

### set_shop_build_parameter_i

`set_shop_build_parameter_i(category, param, value)`

No. 840. Does nothing in the PC version. Called 5 times in Xillia, 3 times in Xillia 2.

1. `category` (int): category; one of [SHOP_BUILD](#constants-of-shop_build)
2. `param` (int): number of the setting; one of [SHOP_BUILD_PARAM](#constants-of-shop_build_param)
3. `value` (int): depends on argument 2

### set_player_level

`set_player_level(arg1, arg2)`

No. 843. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### btl_is_zoom

`btl_is_zoom()`

No. 845. Called 214 times in Xillia, 229 times in Xillia 2.

### btl_set_element_damage_rate_default

`btl_set_element_damage_rate_default(arg1, arg2)`

No. 846. Does nothing in the PC version. Called 17 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown

### btl_set_magic_arts_enable

`btl_set_magic_arts_enable(unit, arts, enable)`

No. 847. Called 14 times in Xillia, 24 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)
3. `enable` (int): 1 on, 0 off; often 0, 1

### boot_menu_shop

`boot_menu_shop(shop_type)`

No. 848. Called 26 times in Xillia, 22 times in Xillia 2.

1. `shop_type` (int): shop type; one of [SHOP_TYPE](#constants-of-shop_type)

### reset_key_profile

`reset_key_profile(arg1)`

No. 849. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown

### reset_configuration

`reset_configuration()`

No. 850. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### get_menu_unit_status_data_paramater_f

`get_menu_unit_status_data_paramater_f(unit_id, param, arg3)`

No. 851. Returns `float`: depends on argument 2. Does nothing in the PC version. Called 27 times in Xillia, 27 times in Xillia 2.

1. `unit_id` (int): unit in the battle; one of [UNIT_ID](#constants-of-unit_id)
2. `param` (int): number of the setting; one of [MENU_UNIT](#constants-of-menu_unit)
3. `arg3` (type unknown): unknown

### set_terrain_radius

`set_terrain_radius(id, arg2)`

No. 852. Called 28 times in Xillia, 15 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (float): unknown

### enable_navigation_map

`enable_navigation_map(enable)`

No. 853. Called 80 times in Xillia, 89 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 1, 0

### get_world_map_data_parameter_i

`get_world_map_data_parameter_i(world_map_id, param, arg3)`

No. 855. Returns `void *`: depends on argument 2. Does nothing in the PC version. Called 9 times in Xillia, 19 times in Xillia 2.

1. `world_map_id` (int): world map id; often 0
2. `param` (int): number of the setting; one of [WORLD_MAP_DATA](#constants-of-world_map_data)
3. `arg3` (int): unknown; often 0

### get_world_map_data_parameter_f

`get_world_map_data_parameter_f(world_map_id, param, arg3)`

No. 856. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 3 times in Xillia, 6 times in Xillia 2.

1. `world_map_id` (int): world map id; often 0
2. `param` (int): number of the setting; one of [WORLD_MAP_DATA](#constants-of-world_map_data)
3. `arg3` (int): unknown; often 0

### get_world_map_data_parameter_s

`get_world_map_data_parameter_s(world_map_id, param, arg3)`

No. 857. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 5 times in Xillia, 9 times in Xillia 2.

1. `world_map_id` (int): world map id; often 0
2. `param` (int): number of the setting; one of [WORLD_MAP_DATA](#constants-of-world_map_data)
3. `arg3` (int): unknown; often 0

### get_bottle_count

`get_bottle_count()`

No. 858. Called 24 times in Xillia, once in Xillia 2.

### get_debug_event_expl

`get_debug_event_expl(arg1)`

No. 859. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (address): unknown

### set_attachment_user_matrix

`set_attachment_user_matrix(id, attachment_name, user_matrix)`

No. 860. Called 2 times in Xillia, 2 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name
3. `user_matrix` (address): user matrix

### get_attachment_user_matrix

`get_attachment_user_matrix(id, attachment_name, user_matrix)`

No. 861. Called once in Xillia, once in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `attachment_name` (address): attachment name
3. `user_matrix` (address): user matrix, filled in by the function

### mtx_rotation_axis

`mtx_rotation_axis(scale, arg2, arg3)`

No. 862. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

1. `scale` (address): address of a size (x, y, z) (guess)
2. `arg2` (address): unknown
3. `arg3` (type unknown): unknown

### get_attachment_default_color

`get_attachment_default_color(color, arg2, attachment_name, arg4)`

No. 864. Does nothing in the PC version. Called 4 times in Xillia.

1. `color` (address): address of a color (r, g, b, a) (guess)
2. `arg2` (type unknown): unknown
3. `attachment_name` (address): attachment name (guess)
4. `arg4` (int): unknown; often 0

### get_player_status_matrix

`get_player_status_matrix(chara_id, status)`

No. 865. Does nothing in the PC version. Called 6 times in Xillia, 6 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### set_player_status_matrix

`set_player_status_matrix(chara_id, status, value)`

No. 866. Does nothing in the PC version. Called 6 times in Xillia, 6 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)
3. `value` (address): depends on argument 2

### get_player_status_color

`get_player_status_color(chara_id, status)`

No. 867. Does nothing in the PC version. Called 6 times in Xillia, 6 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### set_player_status_color

`set_player_status_color(chara_id, status, value)`

No. 868. Does nothing in the PC version. Called 7 times in Xillia, 7 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)
3. `value` (address): depends on argument 2

### set_system_window_message_value

`set_system_window_message_value(index, value)`

No. 869. Called 70 times in Xillia, 33 times in Xillia 2.

1. `index` (int): index; often 0, 1, 2, 3, 4
2. `value` (address): new value

### set_system_window_select_item_value

`set_system_window_select_item_value(select_index, value_index, value)`

No. 870. Called 14 times in Xillia, 2 times in Xillia 2.

1. `select_index` (int): select index
2. `value_index` (int): value index; often 0, 1, 2
3. `value` (int): new value

### get_item_data_paramater_f

`get_item_data_paramater_f(item_id, param)`

No. 871. Returns `float`: depends on argument 2. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `item_id` (int): item; one of [ITEM](#constants-of-item)
2. `param` (int): number of the setting; one of [ITEM_DATA](#constants-of-item_data)

### get_fame_data_parameter_i

`get_fame_data_parameter_i(fame, param, arg3)`

No. 872. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 10 times in Xillia, 14 times in Xillia 2.

1. `fame` (int): fame; one of [FAME](#constants-of-fame)
2. `param` (int): number of the setting; one of [FAME_DATA](#constants-of-fame_data)
3. `arg3` (int): unknown; often 0

### get_fame_data_parameter_s

`get_fame_data_parameter_s(fame, param, arg3)`

No. 873. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 7 times in Xillia, 7 times in Xillia 2.

1. `fame` (int): fame; one of [FAME](#constants-of-fame)
2. `param` (int): number of the setting; one of [FAME_DATA](#constants-of-fame_data)
3. `arg3` (int): unknown; often 0

### btl_effect_clear_magicarts_effect

`btl_effect_clear_magicarts_effect()`

No. 875. Called 50 times in Xillia, 54 times in Xillia 2.

### get_grade_shop_data_parameter_i

`get_grade_shop_data_parameter_i(grade_shop_id, param, arg3)`

No. 876. Returns `int`: depends on argument 2. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `grade_shop_id` (int): grade shop id; one of [GRADE_SHOP](#constants-of-grade_shop)
2. `param` (int): number of the setting; one of [GRADE_SHOP_DATA](#constants-of-grade_shop_data)
3. `arg3` (int): unknown; often 0

### get_grade_shop_data_parameter_s

`get_grade_shop_data_parameter_s(grade_shop_id, param, arg3)`

No. 877. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 7 times in Xillia, 9 times in Xillia 2.

1. `grade_shop_id` (int): grade shop id; one of [GRADE_SHOP](#constants-of-grade_shop)
2. `param` (int): number of the setting; one of [GRADE_SHOP_DATA](#constants-of-grade_shop_data)
3. `arg3` (int): unknown; often 0

### get_chat_link_list_data_parameter_i

`get_chat_link_list_data_parameter_i(chat_link_id, param, arg3)`

No. 878. Returns `int`: depends on argument 2. Called 8 times in Xillia, 9 times in Xillia 2.

1. `chat_link_id` (int): chat link id
2. `param` (int): number of the setting; one of [CHAT_LINK_DATA](#constants-of-chat_link_data)
3. `arg3` (int): unknown; often 0

### get_chat_link_list_data_parameter_s

`get_chat_link_list_data_parameter_s(chat_link_id, param, arg3)`

No. 879. Returns `int`: depends on argument 2. Called 8 times in Xillia, 5 times in Xillia 2.

1. `chat_link_id` (int): chat link id
2. `param` (int): number of the setting; one of [CHAT_LINK_DATA](#constants-of-chat_link_data)
3. `arg3` (int): unknown; often 0

### boot_menu_top

`boot_menu_top()`

No. 880. Called 2 times in Xillia.

### boot_menu_growth

`boot_menu_growth(chara_id)`

No. 881. Called 2 times in Xillia.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### get_map_action_sound_label

`get_map_action_sound_label(id)`

No. 882. Called 2 times in Xillia, once in Xillia 2.

1. `id` (text): character or object (gadget) by its number

### set_grade_shop_flag

`set_grade_shop_flag(grade_shop_id, enable)`

No. 883. Does nothing in the PC version. Called 8 times in Xillia, 5 times in Xillia 2.

1. `grade_shop_id` (int): grade shop id; one of [GRADE_SHOP](#constants-of-grade_shop)
2. `enable` (int): 1 on, 0 off; often 0, 1

### is_grade_shop_flag

`is_grade_shop_flag(grade_shop_id)`

No. 884. Returns `int`: is bought. Does nothing in the PC version. Called 6 times in Xillia, 8 times in Xillia 2.

1. `grade_shop_id` (int): grade shop id; one of [GRADE_SHOP](#constants-of-grade_shop)

### set_fame_flag

`set_fame_flag(fame, enable)`

No. 886. Does nothing in the PC version. Called 6 times in Xillia, 3 times in Xillia 2.

1. `fame` (int): fame; one of [FAME](#constants-of-fame)
2. `enable` (int): 1 on, 0 off; often 0, 1

### is_fame_flag

`is_fame_flag(fame)`

No. 887. Returns `int`: has fame. Called 26 times in Xillia, 3 times in Xillia 2.

1. `fame` (int): fame; one of [FAME](#constants-of-fame)

### btl_is_skill_enable

`btl_is_skill_enable(unit, skill)`

No. 889. Called 442 times in Xillia, 2,594 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `skill` (int): skill; one of [SKILL](#constants-of-skill)

### btl_effect_set_se

`btl_effect_set_se(effect, se_name, priority, volume)`

No. 890. Returns `u32`. Called 296 times in Xillia, 160 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)
2. `se_name` (text): name of the sound effect
3. `priority` (int): priority; often 0, 1
4. `volume` (float): volume

### btl_effect_is_se_playing

`btl_effect_is_se_playing(unique_id, se_handle)`

No. 891. Called 4 times in Xillia, 2 times in Xillia 2.

1. `unique_id` (int): unique id; one of [CHARA](#constants-of-chara)
2. `se_handle` (int): handle of a playing sound effect

### btl_effect_is_se_loop_attr

`btl_effect_is_se_loop_attr(unique_id, se_handle)`

No. 892. Called 4 times in Xillia, 2 times in Xillia 2.

1. `unique_id` (int): unique id; one of [CHARA](#constants-of-chara)
2. `se_handle` (int): handle of a playing sound effect

### btl_effect_set_se_volume

`btl_effect_set_se_volume(effect, se_handle, volume, msec)`

No. 893. Called 52 times in Xillia, 26 times in Xillia 2.

1. `effect` (int): effect handle; one of [SELF](#constants-of-self)
2. `se_handle` (int): handle of a playing sound effect
3. `volume` (float): volume
4. `msec` (int): duration in milliseconds; often 1000, 500, 100, 200, 1800, 250

### boot_native_save_menu

`boot_native_save_menu()`

No. 894. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### boot_native_load_menu

`boot_native_load_menu()`

No. 895. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### boot_native_quicksave_menu

`boot_native_quicksave_menu()`

No. 896. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### boot_native_quickload_menu

`boot_native_quickload_menu()`

No. 897. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### is_load_done_from_native_load_menu

`is_load_done_from_native_load_menu()`

No. 898. Does nothing in the PC version. Called 14 times in Xillia, 11 times in Xillia 2.

### is_native_ui

`is_native_ui()`

No. 899. Does nothing in the PC version. Called 8 times in Xillia, 7 times in Xillia 2.

### request_menu_change_map

`request_menu_change_map(arg1, arg2, arg3, arg4, arg5, [arg6])`

No. 900. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (text): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown
5. `arg5` (int): unknown
6. `arg6` (int): unknown; optional

### get_system_window_select_index

`get_system_window_select_index()`

No. 901. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

### set_system_window_position

`set_system_window_position(arg1)`

No. 902. Called 32 times in Xillia, 26 times in Xillia 2.

1. `arg1` (address): unknown

### se_play_2d

`se_play_2d(track_no, se_name, volume, pan, event_type, map_change_type)`

No. 903. Called 1,224 times in Xillia, 1,093 times in Xillia 2.

1. `track_no` (int): track of the sound; often 0xf41db
2. `se_name` (text): name of the sound effect
3. `volume` (float): volume
4. `pan` (float): balance between left and right
5. `event_type` (int): kind of event the sound belongs to; one of [SE_EVENT](#constants-of-se_event)
6. `map_change_type` (int): what happens to the sound when the map changes; one of [SE_MAP_CHANGE](#constants-of-se_map_change)

### se_play_3d

`se_play_3d(track_no, se_name, volume, x, y, z, event_type, map_change_type)`

No. 904. Called 248 times in Xillia, 222 times in Xillia 2.

1. `track_no` (type unknown): track of the sound
2. `se_name` (text): name of the sound effect
3. `volume` (float): volume
4. `x` (float): position on the x axis
5. `y` (float): height
6. `z` (float): position on the z axis
7. `event_type` (int): kind of event the sound belongs to; one of [SE_EVENT](#constants-of-se_event)
8. `map_change_type` (int): what happens to the sound when the map changes; one of [SE_MAP_CHANGE](#constants-of-se_map_change)

### se_set_volume

`se_set_volume(track_no, volume, msec)`

No. 905. Called 168 times in Xillia, 90 times in Xillia 2.

1. `track_no` (int): track of the sound
2. `volume` (float): volume
3. `msec` (int): duration in milliseconds; often 0

### se_set_panpot

`se_set_panpot(track_no, pan)`

No. 906. Called 8 times in Xillia, 20 times in Xillia 2.

1. `track_no` (int): track of the sound
2. `pan` (float): balance between left and right

### se_set_position

`se_set_position(track_no, x, y, z)`

No. 907. Called 28 times in Xillia, 8 times in Xillia 2.

1. `track_no` (int): track of the sound
2. `x` (float): position on the x axis
3. `y` (float): height
4. `z` (float): position on the z axis

### se_is_playing

`se_is_playing(track_no)`

No. 908. Called 216 times in Xillia, 157 times in Xillia 2.

1. `track_no` (int): track of the sound

### se_stop

`se_stop(track_no, msec)`

No. 909. Called 492 times in Xillia, 428 times in Xillia 2.

1. `track_no` (int): track of the sound; often 0xf41db
2. `msec` (int): duration in milliseconds; often 30, 16, 10000, 20, 0, 4

### boot_menu_save

`boot_menu_save()`

No. 910. Called 2 times in Xillia, 6 times in Xillia 2.

### boot_menu_load

`boot_menu_load()`

No. 912. Called 8 times in Xillia, 6 times in Xillia 2.

### boot_menu_quick_load

`boot_menu_quick_load()`

No. 913. Called 4 times in Xillia, 3 times in Xillia 2.

### add_system_window_select_item

`add_system_window_select_item(text)`

No. 915. Called 218 times in Xillia, 105 times in Xillia 2.

1. `text` (text): text

### btl_slave_interrupt_attack

`btl_slave_interrupt_attack(unit, arts)`

No. 916. Called 312 times in Xillia, 16 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### get_world_map_data_icon_data_id_from_location_name

`get_world_map_data_icon_data_id_from_location_name(arg1)`

No. 917. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (address): unknown

### set_system_window_select_item_render_num

`set_system_window_select_item_render_num(select_item_count)`

No. 918. Called 5 times in Xillia, 3 times in Xillia 2.

1. `select_item_count` (int): select item count; often 9, 10, 11, 12

### get_player_status_unsigned_i

`get_player_status_unsigned_i(chara_id, status)`

No. 919. Returns `u32`: depends on argument 2. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)

### set_player_status_unsigned_i

`set_player_status_unsigned_i(chara_id, status, value)`

No. 920. Does nothing in the PC version. Called 6 times in Xillia, 6 times in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `status` (int): number of the status value; one of [PLAYER_STATUS](#constants-of-player_status)
3. `value` (int): depends on argument 2

### get_attachment_default_transform

`get_attachment_default_transform(arg1, arg2, arg3, arg4)`

No. 921. Does nothing in the PC version. Called 2 times in Xillia.

1. `arg1` (address): unknown
2. `arg2` (type unknown): unknown
3. `arg3` (address): unknown
4. `arg4` (int): unknown; often 0

### set_player_status_by_initialize_data

`set_player_status_by_initialize_data(arg1)`

No. 925. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown; often 22, 23

### get_debug_information_variable

`get_debug_information_variable()`

No. 926. Returns `void *`. Does nothing in the PC version. Called 8 times in Xillia, 11 times in Xillia 2.

### set_menu_widget_primitive_shader_type

`set_menu_widget_primitive_shader_type(widget, shader_type)`

No. 927. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget
2. `shader_type` (int): shader type; one of [MENU_SHADER](#constants-of-menu_shader)

### set_menu_widget_primitive_blend_set

`set_menu_widget_primitive_blend_set(widget, blend_set)`

No. 928. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget
2. `blend_set` (int): blend set; one of [MENU_BLEND](#constants-of-menu_blend)

### is_map_visit

`is_map_visit(map_name)`

No. 930. Returns `int`: is visited. Called 4 times in Xillia, 3 times in Xillia 2.

1. `map_name` (text): map name

### set_map_visit

`set_map_visit(map_name, visited)`

No. 931. Called 12 times in Xillia, 3 times in Xillia 2.

1. `map_name` (int): map name
2. `visited` (int): visited (1 yes, 0 no); often 1

### btl_ai_shortcut_attack

`btl_ai_shortcut_attack(unit)`

No. 932. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### save_player_attachment_custom_data

`save_player_attachment_custom_data(arg1, arg2)`

No. 933. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (type unknown): unknown

### load_player_attachment_custom_data

`load_player_attachment_custom_data(arg1, arg2)`

No. 934. Does nothing in the PC version. Called 3 times in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (type unknown): unknown

### delete_player_attachment_custom_data

`delete_player_attachment_custom_data(arg1, arg2)`

No. 935. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (type unknown): unknown

### move_menu_gadget_scene_by_define

`move_menu_gadget_scene_by_define(gadget, move_name)`

No. 939. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `gadget` (int): gadget
2. `move_name` (text): move name

### btl_fchat_set_flag

`btl_fchat_set_flag(flag, enable)`

No. 941. Called 182 times in Xillia, 131 times in Xillia 2.

1. `flag` (int): flag; one of [FCHAT_FLAG](#constants-of-fchat_flag)
2. `enable` (int): 1 on, 0 off; often 1

### get_chat_link_list_collect

`get_chat_link_list_collect()`

No. 944. Returns `u32 *`. Called 6 times in Xillia, 3 times in Xillia 2.

### make_menu_name_from_id

`make_menu_name_from_id(arg1, arg2, arg3)`

No. 946. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### push_tool_item_num

`push_tool_item_num()`

No. 947. Called 2 times in Xillia, once in Xillia 2.

### pop_item_num

`pop_item_num()`

No. 948. Called 2 times in Xillia, once in Xillia 2.

### bind_menu_control_scroll_bar_knob

`bind_menu_control_scroll_bar_knob(arg1, arg2)`

No. 949. Does nothing in the PC version. Called 18 times in Xillia, 23 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown

### xpressive_search

`xpressive_search(arg1, arg2, arg3, arg4)`

No. 951. Does nothing in the PC version. Called 930 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 10
3. `arg3` (address): unknown
4. `arg4` (text): unknown

### set_player_status_by_test_play_data

`set_player_status_by_test_play_data(arg1)`

No. 952. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (int): unknown

### get_test_play_status_data_table_num

`get_test_play_status_data_table_num()`

No. 956. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

### get_test_play_status_data_table_name

`get_test_play_status_data_table_name(arg1)`

No. 957. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (int): unknown

### get_test_play_status_data_table_data_id

`get_test_play_status_data_table_data_id(selected)`

No. 958. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

1. `selected` (int): selected (guess)

### btl_effect_create_instance

`btl_effect_create_instance(arg1, arg2)`

No. 959. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown

### set_chat_link_list_data_booted_flag

`set_chat_link_list_data_booted_flag(id, status)`

No. 960. Called 4 times in Xillia, 2 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `status` (int): number of the status value

### set_chat_link_list_data_registered_flag

`set_chat_link_list_data_registered_flag(id, status)`

No. 961. Called 4 times in Xillia, 2 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number
2. `status` (int): number of the status value

### forget_all_growth_status

`forget_all_growth_status(arg1)`

No. 962. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown

### set_event_light_terrain

`set_event_light_terrain(name)`

No. 963. Called 246 times in Xillia, 8 times in Xillia 2.

1. `name` (text): name

### se_play_2d_delay

`se_play_2d_delay(track_no, se_name, volume, pan, event_type, map_change_type, delay)`

No. 966. Called 960 times in Xillia, 340 times in Xillia 2.

1. `track_no` (int): track of the sound
2. `se_name` (text): name of the sound effect
3. `volume` (float): volume
4. `pan` (float): balance between left and right
5. `event_type` (int): kind of event the sound belongs to; one of [SE_EVENT](#constants-of-se_event)
6. `map_change_type` (int): what happens to the sound when the map changes; one of [SE_MAP_CHANGE](#constants-of-se_map_change)
7. `delay` (int): frames to wait before; often 26, 96, 16, 20, 30, 120

### se_play_3d_delay

`se_play_3d_delay(track_no, se_name, volume, x, y, z, event_type, map_change_type, delay)`

No. 967. Called 36 times in Xillia, 15 times in Xillia 2.

1. `track_no` (type unknown): track of the sound
2. `se_name` (text): name of the sound effect
3. `volume` (float): volume
4. `x` (float): position on the x axis
5. `y` (float): height
6. `z` (float): position on the z axis
7. `event_type` (int): kind of event the sound belongs to; one of [SE_EVENT](#constants-of-se_event)
8. `map_change_type` (int): what happens to the sound when the map changes; one of [SE_MAP_CHANGE](#constants-of-se_map_change)
9. `delay` (int): frames to wait before; often 120

### use_download_contents_item

`use_download_contents_item(arg1)`

No. 968. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown

### collect_download_contents_contain_item

`collect_download_contents_contain_item(arg1, arg2, arg3, arg4, arg5)`

No. 969. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown; often 400
4. `arg4` (address): unknown
5. `arg5` (int): unknown; often 400

### collect_new_shop_build_item

`collect_new_shop_build_item(category, arg2, arg3, item_ids, size)`

No. 971. Returns `u32`: item count. Called 5 times in Xillia, 5 times in Xillia 2.

1. `category` (int): category; one of [SHOP_BUILD](#constants-of-shop_build)
2. `arg2` (int): unknown
3. `arg3` (int): unknown
4. `item_ids` (address): item ids, filled in by the function
5. `size` (int): size in bytes; often 2048

### collect_price_cut_item

`collect_price_cut_item(category, arg2, arg3, item_ids, size)`

No. 972. Returns `u32`: item count. Called 5 times in Xillia, 5 times in Xillia 2.

1. `category` (int): category; one of [SHOP_BUILD](#constants-of-shop_build)
2. `arg2` (int): unknown
3. `arg3` (int): unknown
4. `item_ids` (address): item ids, filled in by the function
5. `size` (int): size in bytes; often 2048

### btl_ai_set_priority_target

`btl_ai_set_priority_target(unit, target_unit, frames)`

No. 973. Called 152 times in Xillia, 122 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `target_unit` (int): unit in the battle that is the target; one of [SELF](#constants-of-self)
3. `frames` (float): duration in frames

### btl_release_over_kill

`btl_release_over_kill(unit)`

No. 974. Called 104 times in Xillia, 253 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_is_voice_playing

`btl_is_voice_playing(unit, voice)`

No. 975. Called 16 times in Xillia, 36 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [CHARA](#constants-of-chara)
2. `voice` (text): voice

### btl_set_continue_battle

`btl_set_continue_battle(enable)`

No. 976. Called 48 times in Xillia, 11 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 1, 0

### btl_relocate_party_unit

`btl_relocate_party_unit()`

No. 977. Called 10 times in Xillia, 3 times in Xillia 2.

### btl_intrude_encounter_group

`btl_intrude_encounter_group(group, capacity)`

No. 978. Called 4 times in Xillia, once in Xillia 2.

1. `group` (int): group; one of [ENEMY_GROUP](#constants-of-enemy_group)
2. `capacity` (int): capacity; often 4, 5

### btl_camera_reset

`btl_camera_reset()`

No. 980. Called 12 times in Xillia, 25 times in Xillia 2.

### btl_bg_layout_change

`btl_bg_layout_change(layout_no)`

No. 981. Called 6 times in Xillia.

1. `layout_no` (int): layout no; often 1

### update_shop_build_bonus

`update_shop_build_bonus(force)`

No. 982. Called 3 times in Xillia, 2 times in Xillia 2.

1. `force` (int): force (1 yes, 0 no); often 1, 0

### set_npc_view_radius_all

`set_npc_view_radius_all(arg1)`

No. 983. Called 16 times in Xillia.

1. `arg1` (int): on or off (1 or 0)

### get_chat_link_list_data

`get_chat_link_list_data(arg1, chat_link_id)`

No. 984. Called 2 times in Xillia, once in Xillia 2.

1. `arg1` (text): unknown
2. `chat_link_id` (address): chat link id (guess)

### btl_adjust_unit_pos

`btl_adjust_unit_pos()`

No. 985. Called 4 times in Xillia, once in Xillia 2.

### get_play_record_parameter_i

`get_play_record_parameter_i(record, param, arg3)`

No. 986. Returns `int`: depends on argument 2. Called 14 times in Xillia, 12 times in Xillia 2.

1. `record` (int): record; one of [PLAY_RECORD](#constants-of-play_record)
2. `param` (int): number of the setting; one of [PLAY_RECORD_DATA](#constants-of-play_record_data)
3. `arg3` (int): unknown; often 0

### get_play_record_parameter_s

`get_play_record_parameter_s(record, param, arg3)`

No. 988. Returns `int`: depends on argument 2. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `record` (int): record; one of [PLAY_RECORD](#constants-of-play_record)
2. `param` (int): number of the setting; one of [PLAY_RECORD_DATA](#constants-of-play_record_data)
3. `arg3` (int): unknown; often 0

### set_play_record_parameter_i

`set_play_record_parameter_i(record, param, value, arg4)`

No. 989. Does nothing in the PC version. Called 5 times in Xillia, 5 times in Xillia 2.

1. `record` (int): record; one of [PLAY_RECORD](#constants-of-play_record)
2. `param` (int): number of the setting; one of [PLAY_RECORD_DATA](#constants-of-play_record_data)
3. `value` (int): depends on argument 2; often 0
4. `arg4` (int): unknown; often 0

### get_enemy_profile_parameter_i

`get_enemy_profile_parameter_i(selected, arg2, arg3)`

No. 992. Does nothing in the PC version. Called 4 times in Xillia, 5 times in Xillia 2.

1. `selected` (int): selected (guess)
2. `arg2` (int): unknown; often 5
3. `arg3` (int): unknown; often 0

### set_enemy_profile_parameter_i

`set_enemy_profile_parameter_i(arg1, arg2, arg3, arg4)`

No. 993. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown

### initialize_player_status_for_week_mir

`initialize_player_status_for_week_mir()`

No. 994. Called 4 times in Xillia.

### btl_get_encounter_type

`btl_get_encounter_type()`

No. 995. Returns `int`: encounter type, one of [ENCOUNTER](#constants-of-encounter). Called 76 times in Xillia, 118 times in Xillia 2.

### get_npc_speed_from_name

`get_npc_speed_from_name(arg1, arg2, name)`

No. 996. Called 26 times in Xillia, 13 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (float): unknown
3. `name` (int): name

### grayscale_out

`grayscale_out(time, arg2)`

No. 997. Called 2 times in Xillia, 2 times in Xillia 2.

1. `time` (float): time
2. `arg2` (int): unknown

### grayscale_in

`grayscale_in(time)`

No. 998. Called once in Xillia 2.

1. `time` (float): time

### negaposi

`negaposi()`

No. 999. Called 2 times in Xillia, once in Xillia 2.

### cancel_crossfade

`cancel_crossfade()`

No. 1000. Called once in Xillia 2.

### cancel_negaposi

`cancel_negaposi()`

No. 1001. Called 2 times in Xillia, once in Xillia 2.

### movie

`movie(movie_name)`

No. 1002. Called 50 times in Xillia, 19 times in Xillia 2.

1. `movie_name` (text): movie name

### se_play_gadget_motion2d

`se_play_gadget_motion2d(track_no, sound_name, arg3, arg4, arg5, id, arg7, arg8, arg9, arg10, arg11)`

No. 1003. Called 140 times in Xillia, 9 times in Xillia 2.

1. `track_no` (type unknown): track of the sound
2. `sound_name` (text): name of the sound
3. `arg3` (float): unknown
4. `arg4` (int): unknown
5. `arg5` (int): unknown
6. `id` (int): character or object (gadget) by its number (guess)
7. `arg7` (int): unknown
8. `arg8` (int): unknown
9. `arg9` (float): unknown
10. `arg10` (int): unknown
11. `arg11` (float): unknown

### se_play_gadget_motion3d

`se_play_gadget_motion3d(track_no, se_name, volume, event_type, map_change_type, gadget_id, motion_ch, motion_type, frame, play_count, transform)`

No. 1004. Called 36 times in Xillia, 2 times in Xillia 2.

1. `track_no` (type unknown): track of the sound
2. `se_name` (text): name of the sound effect
3. `volume` (float): volume
4. `event_type` (int): kind of event the sound belongs to; one of [SE_EVENT](#constants-of-se_event)
5. `map_change_type` (int): what happens to the sound when the map changes; one of [SE_MAP_CHANGE](#constants-of-se_map_change)
6. `gadget_id` (int): gadget id; one of [CHARA](#constants-of-chara)
7. `motion_ch` (int): motion ch; one of [MOTION_CHANNEL](#constants-of-motion_channel)
8. `motion_type` (int): motion type; often 0
9. `frame` (float): frame
10. `play_count` (int): play count; often 0
11. `transform` (int): bone or part of the model; one of [TRANSFORM](#constants-of-transform)

### rt_sound_ready

`rt_sound_ready(event_name)`

No. 1005. Called 1,416 times in Xillia, 933 times in Xillia 2.

1. `event_name` (text): event name

### rt_sound_go

`rt_sound_go()`

No. 1006. Called 1,416 times in Xillia, 466 times in Xillia 2.

### btl_fchat_is_playing

`btl_fchat_is_playing()`

No. 1007. Called 64 times in Xillia, 36 times in Xillia 2.

### btl_is_enable_conduct_magic

`btl_is_enable_conduct_magic(unit)`

No. 1008. Called 26 times in Xillia, 26 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_conduct_magic

`btl_conduct_magic(unit)`

No. 1009. Called 26 times in Xillia, 26 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_steal_item

`btl_steal_item(unit1, unit2, [arg3])`

No. 1010. Called 2 times in Xillia, once in Xillia 2.

1. `unit1` (int): unit in the battle; one of [CHARA](#constants-of-chara)
2. `unit2` (int): unit in the battle
3. `arg3` (int): unknown; optional

### btl_get_over_limits_rate

`btl_get_over_limits_rate()`

No. 1011. Returns `float`. Called 76 times in Xillia, 177 times in Xillia 2.

### btl_get_nb_player_unit

`btl_get_nb_player_unit()`

No. 1012. Called 76 times in Xillia.

### btl_interface_information_disp_direct

`btl_interface_information_disp_direct(text, kind, icon)`

No. 1014. Called 2 times in Xillia, once in Xillia 2.

1. `text` (text): text
2. `kind` (int): kind; one of [INFORMATION_KIND](#constants-of-information_kind)
3. `icon` (int): icon; one of [INFORMATION_ICON](#constants-of-information_icon)

### disable_npc_from_walker

`disable_npc_from_walker()`

No. 1015. Called 140 times in Xillia, 470 times in Xillia 2.

### get_map_link_list_data_from_point

`get_map_link_list_data_from_point(pos)`

No. 1016. Returns `void *`. Called 14 times in Xillia, 2 times in Xillia 2.

1. `pos` (address): address of a position (x, y, z) (guess)

### get_menu_engine_widget_id

`get_menu_engine_widget_id(arg1)`

No. 1017. Does nothing in the PC version. Called 26 times in Xillia, 33 times in Xillia 2.

1. `arg1` (int): unknown

### get_menu_engine_control_id

`get_menu_engine_control_id(arg1)`

No. 1018. Does nothing in the PC version. Called 26 times in Xillia, 33 times in Xillia 2.

1. `arg1` (int): unknown

### set_npc_base_radius

`set_npc_base_radius(arg1, arg2)`

No. 1021. Called 24 times in Xillia.

1. `arg1` (float): unknown
2. `arg2` (float): unknown

### delete_event

`delete_event()`

No. 1022. Called 10 times in Xillia, 7 times in Xillia 2.

### btl_prefetch_unit

`btl_prefetch_unit(unit_id)`

No. 1023. Called 54 times in Xillia, 5 times in Xillia 2.

1. `unit_id` (int): unit in the battle; one of [UNIT_ID](#constants-of-unit_id)

### get_default_environment

`get_default_environment()`

No. 1024. Called 32 times in Xillia, 52 times in Xillia 2.

### is_event_start_condition

`is_event_start_condition(event_name)`

No. 1025. Called 6 times in Xillia, 2 times in Xillia 2.

1. `event_name` (text): event name

### chat_sound_play

`chat_sound_play(arg1, volume, panpot)`

No. 1026. Called 278 times in Xillia, 47 times in Xillia 2.

1. `arg1` (text): unknown
2. `volume` (float): volume
3. `panpot` (float): balance between left and right

### chat_sound_set_volume

`chat_sound_set_volume(sound_name, volume, arg3)`

No. 1027. Called 34 times in Xillia, 19 times in Xillia 2.

1. `sound_name` (text): name of the sound
2. `volume` (float): volume
3. `arg3` (int): unknown

### chat_sound_set_panpot

`chat_sound_set_panpot(sound_name, panpot, arg3)`

No. 1028. Called 34 times in Xillia, 19 times in Xillia 2.

1. `sound_name` (text): name of the sound
2. `panpot` (float): balance between left and right
3. `arg3` (int): unknown

### chat_sound_stop

`chat_sound_stop(sound_name, arg2)`

No. 1029. Called 16 times in Xillia.

1. `sound_name` (text): name of the sound
2. `arg2` (int): unknown

### chat_sound_suspend_playend

`chat_sound_suspend_playend(sound_name)`

No. 1030. Called 50 times in Xillia, 17 times in Xillia 2.

1. `sound_name` (text): name of the sound

### btl_interface_magicarts_name_disp_by_id

`btl_interface_magicarts_name_disp_by_id(arts, index)`

No. 1031. Called 14 times in Xillia, 12 times in Xillia 2.

1. `arts` (int): arts; one of [ARTS](#constants-of-arts)
2. `index` (int): index; often 1

### btl_set_initial_event

`btl_set_initial_event(enable)`

No. 1034. Called 40 times in Xillia, 20 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_set_disable_input

`btl_set_disable_input(input, disable)`

No. 1035. Called 146 times in Xillia, 66 times in Xillia 2.

1. `input` (int): input; one of [DISABLE_INPUT](#constants-of-disable_input)
2. `disable` (int): 1 disabled, 0 enabled; often 0, 1

### btl_replace_party_unit

`btl_replace_party_unit(slot_a, slot_b)`

No. 1036. Called 16 times in Xillia, 11 times in Xillia 2.

1. `slot_a` (int): slot
2. `slot_b` (int): slot; often 0, 1

### is_defeat_history

`is_defeat_history(unit_id)`

No. 1037. Returns `int`: is defeated. Called 20 times in Xillia, 24 times in Xillia 2.

1. `unit_id` (int): unit in the battle; one of [UNIT_ID](#constants-of-unit_id)

### request_system_window_next_page

`request_system_window_next_page()`

No. 1038. Called 16 times in Xillia, 7 times in Xillia 2.

### get_debug_bitflag_expl

`get_debug_bitflag_expl(scenario_flag, arg2, arg3, arg4)`

No. 1039. Does nothing in the PC version. Called 8 times in Xillia, 6 times in Xillia 2.

1. `scenario_flag` (int): number of the story flag (guess)
2. `arg2` (address): unknown; often 0
3. `arg3` (address): unknown; often 0
4. `arg4` (address): unknown; often 0

### get_auto_item_slot_max_num

`get_auto_item_slot_max_num()`

No. 1040. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### music_fade

`music_fade(volume, frames)`

No. 1043. Called 578 times in Xillia, 132 times in Xillia 2.

1. `volume` (float): volume
2. `frames` (int): duration in frames; often 120

### btl_ai_select_heal_magic_arts

`btl_ai_select_heal_magic_arts(unit)`

No. 1044. Returns `int`: arts. Called 76 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### request_get_fame

`request_get_fame(fame, flag)`

No. 1045. Called 23 times in Xillia, 7 times in Xillia 2.

1. `fame` (int): fame; one of [FAME](#constants-of-fame)
2. `flag` (int): flag; one of [FAME_REQUEST](#constants-of-fame_request)

### is_any_chat_link_list_data_registered_flag_on

`is_any_chat_link_list_data_registered_flag_on()`

No. 1046. Called once in Xillia, 2 times in Xillia 2.

### howl_encount_symbol

`howl_encount_symbol(id)`

No. 1048. Called 2 times in Xillia, once in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### btl_set_over_limits_rate

`btl_set_over_limits_rate(rate)`

No. 1049. Called 8 times in Xillia, 3 times in Xillia 2.

1. `rate` (float): factor

### btl_is_over_limits_cap

`btl_is_over_limits_cap()`

No. 1050. Called 2 times in Xillia, once in Xillia 2.

### btl_is_over_limits_ready

`btl_is_over_limits_ready()`

No. 1051. Called 2 times in Xillia.

### initialize_player_element_endurance

`initialize_player_element_endurance(arg1, arg2)`

No. 1052. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### btl_set_keep_over_limits

`btl_set_keep_over_limits(enable)`

No. 1053. Called 20 times in Xillia, 4 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_clear_over_limits

`btl_clear_over_limits()`

No. 1054. Called 8 times in Xillia, 4 times in Xillia 2.

### set_menu_widget_primitive_render_pass_type

`set_menu_widget_primitive_render_pass_type(widget, render_pass_type)`

No. 1055. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `widget` (int): widget
2. `render_pass_type` (int): render pass type; one of [MENU_RENDER_PASS](#constants-of-menu_render_pass)

### mtx_calculate

`mtx_calculate(mtx1, mtx2, pos, rot)`

No. 1056. Does nothing in the PC version. Called 7 times in Xillia, 7 times in Xillia 2.

1. `mtx1` (address): address of a 4x4 matrix (guess)
2. `mtx2` (address): address of a 4x4 matrix (guess)
3. `pos` (address): address of a position (x, y, z) (guess)
4. `rot` (address): address of a rotation (x, y, z) (guess)

### btl_blur

`btl_blur(arg1, arg2, arg3, arg4, time)`

No. 1059. Called 18 times in Xillia, 24 times in Xillia 2.

1. `arg1` (float): unknown
2. `arg2` (float): unknown
3. `arg3` (float): unknown
4. `arg4` (float): unknown
5. `time` (float): time

### btl_set_wait_init_script

`btl_set_wait_init_script(wait_init_script)`

No. 1060. Called 4 times in Xillia, 8 times in Xillia 2.

1. `wait_init_script` (int): wait init script; often 0, 1

### btl_interface_hide_mystic

`btl_interface_hide_mystic(hide, frames)`

No. 1061. Called 64 times in Xillia, 88 times in Xillia 2.

1. `hide` (int): 1 hidden, 0 shown; often 0, 1
2. `frames` (float): duration in frames

### sound_event_start

`sound_event_start()`

No. 1062. Called 1,356 times in Xillia, 414 times in Xillia 2.

### btl_entry_party

`btl_entry_party(chara_id)`

No. 1063. Called 4 times in Xillia.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### boot_native_commerce_store

`boot_native_commerce_store()`

No. 1064. Does nothing in the PC version. Called 4 times in Xillia, 3 times in Xillia 2.

### btl_interface_hide_event

`btl_interface_hide_event(enable)`

No. 1065. Called 16 times in Xillia, 13 times in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 1, 0

### btl_finish_mystic

`btl_finish_mystic()`

No. 1066. Called 32 times in Xillia, 44 times in Xillia 2.

### btl_fighting_chat_pause_check_command

`btl_fighting_chat_pause_check_command()`

No. 1067. Called 24 times in Xillia, 15 times in Xillia 2.

### btl_fighting_chat_resume_check_command

`btl_fighting_chat_resume_check_command()`

No. 1068. Called 20 times in Xillia, 8 times in Xillia 2.

### btl_get_magic_arts_rank

`btl_get_magic_arts_rank(unit, arts)`

No. 1069. Returns `int`: arts rank. Called 150 times in Xillia, 425 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_stop_time

`btl_stop_time(user_kind, arg2)`

No. 1070. Called 4 times in Xillia, 3 times in Xillia 2.

1. `user_kind` (int): user kind; often 1
2. `arg2` (float): unknown

### is_ex_new_load_done_from_native_load_menu

`is_ex_new_load_done_from_native_load_menu()`

No. 1071. Does nothing in the PC version. Called 4 times in Xillia, 4 times in Xillia 2.

### get_player_magic_arts_rank

`get_player_magic_arts_rank(chara_id, arts)`

No. 1072. Returns `int`: rank. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_result_camera_set

`btl_result_camera_set(from, at, fov)`

No. 1073. Called 316 times in Xillia, 188 times in Xillia 2.

1. `from` (address of `Vec3`): camera position
2. `at` (address of `Vec3`): address of the point the camera looks at
3. `fov` (float): field of view of the camera

### btl_fchat_boot

`btl_fchat_boot(boot_flag)`

No. 1074. Called 22 times in Xillia, 12 times in Xillia 2.

1. `boot_flag` (int): boot flag; one of [FCHAT_FLAG](#constants-of-fchat_flag)

### btl_exchange_party_unit

`btl_exchange_party_unit(out_slot, in_slot)`

No. 1075. Called 4 times in Xillia, once in Xillia 2.

1. `out_slot` (int): out slot; often 3
2. `in_slot` (int): in slot; often 4

### btl_fchat_set_skip_check_start_boot

`btl_fchat_set_skip_check_start_boot(skip)`

No. 1076. Called 18 times in Xillia, 9 times in Xillia 2.

1. `skip` (int): skip; often 1

### push_grade_shop_flag

`push_grade_shop_flag()`

No. 1077. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### load_sound_stream_pack

`load_sound_stream_pack(pack_name)`

No. 1078. Called 8 times in Xillia, 3 times in Xillia 2.

1. `pack_name` (text): pack name

### is_request_get_fame_working

`is_request_get_fame_working(arg1)`

No. 1079. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### btl_bg_mystic_begin

`btl_bg_mystic_begin(frames)`

No. 1080. Called 32 times in Xillia, 46 times in Xillia 2.

1. `frames` (float): duration in frames

### btl_bg_mystic_end

`btl_bg_mystic_end(frames)`

No. 1081. Called 64 times in Xillia, 91 times in Xillia 2.

1. `frames` (float): duration in frames

### prefetch_event

`prefetch_event(event_name, arg2)`

No. 1082. Called 8 times in Xillia, 7 times in Xillia 2.

1. `event_name` (text): event name
2. `arg2` (text): unknown

### btl_effect_set_se_2d

`btl_effect_set_se_2d(unique_id, label, priority, vol)`

No. 1083. Returns `u32`. Called 2 times in Xillia, 2 times in Xillia 2.

1. `unique_id` (int): unique id; one of [CHARA](#constants-of-chara)
2. `label` (text): label
3. `priority` (int): priority; often 0
4. `vol` (float): volume

### btl_ai_mystic_attack

`btl_ai_mystic_attack(unit, arts)`

No. 1084. Called 6 times in Xillia, 8 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### is_world_map_all_close

`is_world_map_all_close()`

No. 1085. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### btl_is_stop_time

`btl_is_stop_time(arg1)`

No. 1086. Called 2 times in Xillia.

1. `arg1` (int): unknown; often 0

### btl_is_mystic

`btl_is_mystic()`

No. 1087. Called 2 times in Xillia, once in Xillia 2.

### btl_abort_battle

`btl_abort_battle()`

No. 1088. Called 4 times in Xillia, 7 times in Xillia 2.

### btl_get_nb_enemy_stock

`btl_get_nb_enemy_stock()`

No. 1089. Called 4 times in Xillia, 3 times in Xillia 2.

### btl_prefetch_encounter_group

`btl_prefetch_encounter_group(group)`

No. 1091. Called 2 times in Xillia.

1. `group` (int): group; one of [ENEMY_GROUP](#constants-of-enemy_group)

### set_menu_gadget_param_i

`set_menu_gadget_param_i(gadget, param, value)`

No. 1092. Does nothing in the PC version. Called 4 times in Xillia, 6 times in Xillia 2.

1. `gadget` (int): gadget
2. `param` (int): number of the setting; one of [MENU_GADGET_I](#constants-of-menu_gadget_i)
3. `value` (int): depends on argument 2

### btl_reset_target

`btl_reset_target(unit)`

No. 1094. Called 2 times in Xillia.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_set_hide_target_cursor

`btl_set_hide_target_cursor(hide)`

No. 1095. Called 64 times in Xillia, 4 times in Xillia 2.

1. `hide` (int): 1 hidden, 0 shown; often 0, 1

### btl_set_hide_field_edge

`btl_set_hide_field_edge(enable)`

No. 1096. Called 8 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### get_growth_status_num_orb_sheet

`get_growth_status_num_orb_sheet(chara_id)`

No. 1097. Returns `int`: orb sheet count. Called 6 times in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)

### is_talked_npc_from_id

`is_talked_npc_from_id(npc_id)`

No. 1098. Returns `int`: is talked. Called 2 times in Xillia, once in Xillia 2.

1. `npc_id` (text): npc id

### get_location_map_open_frame

`get_location_map_open_frame()`

No. 1099. Returns `float`. Called 2 times in Xillia, once in Xillia 2.

### get_location_map_open_count

`get_location_map_open_count()`

No. 1100. Called 2 times in Xillia, once in Xillia 2.

### get_build_date

`get_build_date()`

No. 1101. Does nothing in the PC version. Called 4 times in Xillia, 4 times in Xillia 2.

### is_growth_menu_scene_permission_list

`is_growth_menu_scene_permission_list(arg1)`

No. 1102. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown

### clear_growth_menu_scene_permission_list

`clear_growth_menu_scene_permission_list()`

No. 1103. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### add_growth_menu_scene_permission_list

`add_growth_menu_scene_permission_list(maker, arg2)`

No. 1104. Does nothing in the PC version. Called 4 times in Xillia, 4 times in Xillia 2.

1. `maker` (int): maker; one of [PERMISSION_LIST](#constants-of-permission_list)
2. `arg2` (address): unknown; often 0

### command_growth_menu_arrow

`command_growth_menu_arrow(command, arg2)`

No. 1105. Does nothing in the PC version. Called 5 times in Xillia, 5 times in Xillia 2.

1. `command` (int): address of the command structure; one of [GROWTH_ARROW](#constants-of-growth_arrow)
2. `arg2` (int): unknown; often 0

### credit

`credit([arg1])`

No. 1106. Called 4 times in Xillia, 6 times in Xillia 2.

1. `arg1` (text): unknown; optional

### get_growth_model_node_position

`get_growth_model_node_position(arg1, arg2, arg3)`

No. 1107. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### find_growth_first_essential_skill_node_id

`find_growth_first_essential_skill_node_id(chara_id, orb_sheet)`

No. 1108. Returns `int`: node id. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `orb_sheet` (int): Lilium Orb sheet

### se_play_line

`se_play_line(track_no, se_name, volume, arg4, arg5, arg6, arg7, arg8, arg9, event_type, map_change_type)`

No. 1109. Called 2 times in Xillia.

1. `track_no` (type unknown): track of the sound
2. `se_name` (text): name of the sound effect
3. `volume` (float): volume
4. `arg4` (float): unknown
5. `arg5` (float): unknown
6. `arg6` (float): unknown
7. `arg7` (float): unknown
8. `arg8` (float): unknown
9. `arg9` (float): unknown
10. `event_type` (int): kind of event the sound belongs to; one of [SE_EVENT](#constants-of-se_event)
11. `map_change_type` (int): what happens to the sound when the map changes; one of [SE_MAP_CHANGE](#constants-of-se_map_change)

### replace_menu_widget_texture_detail

`replace_menu_widget_texture_detail(widget, texture_name, new_texture, arg4, arg5)`

No. 1110. Does nothing in the PC version. Called 7 times in Xillia, 11 times in Xillia 2.

1. `widget` (int): widget
2. `texture_name` (address): texture name
3. `new_texture` (int): new texture
4. `arg4` (int): unknown; often 12
5. `arg5` (int): unknown; often 0

### btl_ai_select_target_party

`btl_ai_select_target_party(unit, arts)`

No. 1111. Returns `int`: unit in the battle that is the target. Called 152 times in Xillia, 118 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### btl_is_boss_battle

`btl_is_boss_battle()`

No. 1112. Does nothing in the PC version. Called 76 times in Xillia, 59 times in Xillia 2.

### btl_interface_action_button_set_pos_3d

`btl_interface_action_button_set_pos_3d(item_id, arg2)`

No. 1113. Called 8 times in Xillia, 8 times in Xillia 2.

1. `item_id` (int): item
2. `arg2` (address): unknown

### get_menu_growth_scene_param_other

`get_menu_growth_scene_param_other(arg1, arg2, arg3)`

No. 1114. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown; often 2
2. `arg2` (int): unknown; often 1
3. `arg3` (address): unknown

### set_menu_growth_scene_param_other

`set_menu_growth_scene_param_other(arg1, arg2, arg3)`

No. 1115. Does nothing in the PC version. Called 5 times in Xillia, 5 times in Xillia 2.

1. `arg1` (int): unknown; often 1
2. `arg2` (int): unknown; often 1, 2, 3, 4, 5
3. `arg3` (address): unknown

### is_exist_motion

`is_exist_motion(id, arg2)`

No. 1116. Called 18 times in Xillia, 9 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `arg2` (text): unknown

### get_conversation_look_type

`get_conversation_look_type(id)`

No. 1117. Returns `int`: look type. Called 20 times in Xillia, 10 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### set_conversation_look_type

`set_conversation_look_type(id, look_type)`

No. 1118. Called 36 times in Xillia, 18 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `look_type` (int): look type; one of [NPC_LOOK](#constants-of-npc_look)

### get_battle_book_data_collection

`get_battle_book_data_collection()`

No. 1119. Returns `void *`. Does nothing in the PC version. Called 4 times in Xillia, 2 times in Xillia 2.

### btl_force_defeat

`btl_force_defeat(unit)`

No. 1120. Called 4 times in Xillia.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### btl_effect_manager_load_se_pack

`btl_effect_manager_load_se_pack(file_name)`

No. 1121. Called 32 times in Xillia, 43 times in Xillia 2.

1. `file_name` (text): name of the file

### btl_effect_manager_unload_se_pack

`btl_effect_manager_unload_se_pack()`

No. 1122. Called 64 times in Xillia, 88 times in Xillia 2.

### btl_effect_manager_is_load_complete_se_pack

`btl_effect_manager_is_load_complete_se_pack()`

No. 1123. Called 30 times in Xillia, 41 times in Xillia 2.

### btl_effect_manager_is_onmem_entry_se

`btl_effect_manager_is_onmem_entry_se(se_name)`

No. 1124. Called 2,300 times in Xillia, 2,120 times in Xillia 2.

1. `se_name` (address): name of the sound effect (guess)

### btl_effect_create_se_use_se_pack

`btl_effect_create_se_use_se_pack(owner, enable)`

No. 1125. Returns `int`: effect handle. Called 2,300 times in Xillia, 2,120 times in Xillia 2.

1. `owner` (int): unit the effect belongs to; one of [SELF](#constants-of-self)
2. `enable` (int): 1 on, 0 off (guess); often 1, 0

### check_has_not_default_hair

`check_has_not_default_hair(arg1)`

No. 1126. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown

### check_has_not_default_costume

`check_has_not_default_costume(arg1)`

No. 1127. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (type unknown): unknown

### btl_set_element_endurance

`btl_set_element_endurance(unit, element, value)`

No. 1128. Called 2 times in Xillia, once in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `element` (int): element; one of [ELEMENT](#constants-of-element)
3. `value` (int): new value

### btl_get_element_endurance

`btl_get_element_endurance(unit, element)`

No. 1129. Returns `float`: endurance. Called 2 times in Xillia, once in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `element` (int): element; one of [ELEMENT](#constants-of-element)

### btl_set_condition

`btl_set_condition(unit, condition, enable, time_rate, effect)`

No. 1130. Called 26 times in Xillia, 56 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `condition` (int): condition; one of [CONDITION](#constants-of-condition)
3. `enable` (int): 1 on, 0 off; often 0, 1
4. `time_rate` (float): time rate
5. `effect` (float): effect handle

### btl_clear_corpse

`btl_clear_corpse()`

No. 1131. Called 16 times in Xillia.

### btl_restrain_update_counter

`btl_restrain_update_counter(enable)`

No. 1132. Called 32 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_get_encounter_group

`btl_get_encounter_group(index)`

No. 1133. Called 14 times in Xillia, 44 times in Xillia 2.

1. `index` (int): index; often 0

### btl_get_magic_arts_cost_tp

`btl_get_magic_arts_cost_tp(unit, arts)`

No. 1134. Returns `int`: cost tp. Called 2 times in Xillia, 59 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `arts` (int): arts; one of [ARTS](#constants-of-arts)

### get_stay_frame

`get_stay_frame(id)`

No. 1135. Returns `float`. Called 4 times in Xillia, once in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### is_growth_status_complete_orb_sheet_all

`is_growth_status_complete_orb_sheet_all(arg1, arg2)`

No. 1136. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0

### find_growth_current_depth_enable_plane

`find_growth_current_depth_enable_plane(chara_id, orb_sheet, arg3, arg4, arg5, arg6, arg7)`

No. 1138. Does nothing in the PC version. Called 4 times in Xillia.

1. `chara_id` (type unknown): character (guess)
2. `orb_sheet` (int): Lilium Orb sheet (guess)
3. `arg3` (address): unknown
4. `arg4` (int): unknown; often 16
5. `arg5` (address): unknown
6. `arg6` (address): unknown
7. `arg7` (int): unknown; often 0

### btl_set_timer

`btl_set_timer(unit, flag_id, frames)`

No. 1139. Called 126 times in Xillia, 262 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)
2. `flag_id` (int): flag id; one of [UNIT_FLAG](#constants-of-unit_flag)
3. `frames` (float): duration in frames

### request_menu_update_pc_model

`request_menu_update_pc_model(arg1)`

No. 1140. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (int): unknown

### encount

`encount(arg1)`

No. 1141. Does nothing in the PC version. Called 6 times in Xillia, 50 times in Xillia 2.

1. `arg1` (address): unknown

### btl_is_bg

`btl_is_bg(bg)`

No. 1142. Called 2 times in Xillia, once in Xillia 2.

1. `bg` (int): bg; one of [BATTLE_BG](#constants-of-battle_bg)

### btl_is_encounter_group

`btl_is_encounter_group(group)`

No. 1143. Called 2 times in Xillia, once in Xillia 2.

1. `group` (int): group; one of [ENEMY_GROUP](#constants-of-enemy_group)

### btl_is_debug_aging

`btl_is_debug_aging()`

No. 1144. Does nothing in the PC version. Called 2 times in Xillia, once in Xillia 2.

### get_screen_pos

`get_screen_pos(arg1, arg2)`

No. 1145. Called 2 times in Xillia, 2 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (address): unknown

### btl_bg_is_fall

`btl_bg_is_fall()`

No. 1146. Called 76 times in Xillia, 59 times in Xillia 2.

### clear_encount_symbol_resume_data

`clear_encount_symbol_resume_data()`

No. 1147. Called 4 times in Xillia, 7 times in Xillia 2.

### set_event_list_update_flag

`set_event_list_update_flag(event_list_id, is_updated)`

No. 1148. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `event_list_id` (int): event list id; one of [EVENT_LIST](#constants-of-event_list)
2. `is_updated` (int): is updated

### is_event_list_update_flag

`is_event_list_update_flag(event_list_id)`

No. 1149. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `event_list_id` (int): event list id; one of [EVENT_LIST](#constants-of-event_list)

### set_event_list_new_flag

`set_event_list_new_flag(event_list_id, is_new)`

No. 1150. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `event_list_id` (int): event list id; one of [EVENT_LIST](#constants-of-event_list)
2. `is_new` (int): is new

### is_event_list_new_flag

`is_event_list_new_flag(event_list_id)`

No. 1151. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

1. `event_list_id` (int): event list id; one of [EVENT_LIST](#constants-of-event_list)

### btl_restrain_consume_tp

`btl_restrain_consume_tp(enable)`

No. 1152. Called 24 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_restrain_auto_item

`btl_restrain_auto_item(enable)`

No. 1153. Called 40 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_set_time_limit

`btl_set_time_limit(enable, arg2)`

No. 1154. Called 2 times in Xillia, once in Xillia 2.

1. `enable` (int): 1 on, 0 off; often 1
2. `arg2` (float): unknown

### get_growth_status_fixed_param_i

`get_growth_status_fixed_param_i(param)`

No. 1155. Returns `int`: depends on argument 1. Does nothing in the PC version. Called 4 times in Xillia.

1. `param` (int): number of the setting; one of [GROWTH_FIXED_I](#constants-of-growth_fixed_i)

### get_growth_status_variable_param_i

`get_growth_status_variable_param_i(chara_id, param)`

No. 1156. Returns `int`: depends on argument 2. Does nothing in the PC version. Called 4 times in Xillia.

1. `chara_id` (int): character; one of [CHARA](#constants-of-chara)
2. `param` (int): number of the setting; one of [GROWTH_VARIABLE_I](#constants-of-growth_variable_i)

### get_growth_num_node_getting_order

`get_growth_num_node_getting_order(arg1)`

No. 1158. Returns `u32`. Does nothing in the PC version. Called 2 times in Xillia.

1. `arg1` (int): unknown

### get_growth_node_getting_order

`get_growth_node_getting_order(arg1, arg2, arg3, arg4)`

No. 1159. Does nothing in the PC version. Called 2 times in Xillia.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (address): unknown
4. `arg4` (address): unknown

### pring_debug_growth_node_getting_order

`pring_debug_growth_node_getting_order(arg1)`

No. 1160. Does nothing in the PC version. Called 2 times in Xillia.

1. `arg1` (int): unknown

### is_debug_match_growth_node_getting_order

`is_debug_match_growth_node_getting_order(arg1, arg2)`

No. 1161. Returns `u32`. Does nothing in the PC version. Called 2 times in Xillia.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0

### btl_restrain_drop_item

`btl_restrain_drop_item(enable)`

No. 1162. Called 20 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 1

### btl_restrain_super_guard

`btl_restrain_super_guard(enable)`

No. 1163. Called 4 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_bg_set_disable_fall

`btl_bg_set_disable_fall(disable_fall)`

No. 1164. Called 2 times in Xillia.

1. `disable_fall` (int): disable fall; often 1

### btl_fill_over_limits

`btl_fill_over_limits(rate)`

No. 1165. Called 20 times in Xillia, 12 times in Xillia 2.

1. `rate` (float): factor

### check_use_tool_item_data

`check_use_tool_item_data(chara_id, item_id, arg3)`

No. 1166. Does nothing in the PC version. Called 3 times in Xillia, 3 times in Xillia 2.

1. `chara_id` (int): character (guess)
2. `item_id` (int): item (guess)
3. `arg3` (int): unknown; often 1, 0

### update_current_event_list_no

`update_current_event_list_no()`

No. 1167. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### boot_menu_configuration

`boot_menu_configuration(arg1)`

No. 1168. Called 8 times in Xillia, 6 times in Xillia 2.

1. `arg1` (int): unknown; often 1

### btl_is_finish

`btl_is_finish()`

No. 1169. Called 32 times in Xillia, 45 times in Xillia 2.

### btl_restrain_all_condition

`btl_restrain_all_condition(enable)`

No. 1170. Called 40 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### is_regist_event_information

`is_regist_event_information()`

No. 1173. Called 2 times in Xillia, 8 times in Xillia 2.

### get_encount_symbol_from_id

`get_encount_symbol_from_id(id)`

No. 1174. Called 4 times in Xillia, 5 times in Xillia 2.

1. `id` (text): character or object (gadget) by its number

### copy_configuration_to_temporary

`copy_configuration_to_temporary()`

No. 1175. Does nothing in the PC version. Called once in Xillia, once in Xillia 2.

### unregist_chat_navigation

`unregist_chat_navigation(id)`

No. 1176. Called once in Xillia, once in Xillia 2.

1. `id` (int): character or object (gadget) by its number

### btl_restrain_fill_over_limits

`btl_restrain_fill_over_limits(enable)`

No. 1177. Called 4 times in Xillia.

1. `enable` (int): 1 on, 0 off; often 0, 1

### btl_recovery_all

`btl_recovery_all(unit)`

No. 1178. Called 28 times in Xillia, 12 times in Xillia 2.

1. `unit` (int): unit in the battle; one of [SELF](#constants-of-self)

### set_system_window_pad_index

`set_system_window_pad_index(arg1)`

No. 1179. Does nothing in the PC version. Called 2 times in Xillia, 16 times in Xillia 2.

1. `arg1` (int): unknown; often 0

### get_result_gadget_id

`get_result_gadget_id(id)`

No. 1180. Called 4 times in Xillia, 12 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; often 2, 7, 6, 3, 8, 9

### boot_native_login_ui

`boot_native_login_ui()`

No. 1181. Does nothing in the PC version. Called 4 times in Xillia, 3 times in Xillia 2.

### is_online

`is_online()`

No. 1182. Does nothing in the PC version. Called 4 times in Xillia, 3 times in Xillia 2.

### is_parental_lock

`is_parental_lock()`

No. 1183. Does nothing in the PC version. Called 4 times in Xillia, 3 times in Xillia 2.

### get_button_id_to_icon_id_string

`get_button_id_to_icon_id_string(button, size)`

No. 1184. Returns `void *`: icon name. Does nothing in the PC version. Called 2 times in Xillia, 2 times in Xillia 2.

1. `button` (int): button; one of [BUTTON](#constants-of-button)
2. `size` (int): size in bytes; often 35

### btl_add_record_value

`btl_add_record_value(record, added)`

No. 1185. Called 16 times in Xillia, 54 times in Xillia 2.

1. `record` (int): record; one of [PLAY_RECORD](#constants-of-play_record)
2. `added` (int): added; often 1

### btl_effect_manager_all_stop_use_se_pack

`btl_effect_manager_all_stop_use_se_pack(msec)`

No. 1186. Called 32 times in Xillia, 38 times in Xillia 2.

1. `msec` (int): duration in milliseconds; often 500

### reset_scenario_chara

`reset_scenario_chara()`

No. 1187. Does nothing in the PC version. Called 2 times in Xillia 2.

### register_render_gadget_before

`register_render_gadget_before(id1, id2)`

No. 1188. Does nothing in the PC version. Called 47 times in Xillia 2.

1. `id1` (int): character or object (gadget) by its number (guess)
2. `id2` (int): character or object (gadget) by its number (guess)

### register_render_gadget_after

`register_render_gadget_after(id1, id2)`

No. 1189. Does nothing in the PC version. Called 47 times in Xillia 2.

1. `id1` (int): character or object (gadget) by its number (guess)
2. `id2` (int): character or object (gadget) by its number (guess)

### change_to_parallel_map

`change_to_parallel_map(arg1, arg2, arg3, arg4, arg5, arg6)`

No. 1191. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 10
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown; often 10
5. `arg5` (int): unknown; often 0
6. `arg6` (float): unknown

### is_first_party_in

`is_first_party_in(arg1)`

No. 1192. Does nothing in the PC version. Called 7 times in Xillia 2.

1. `arg1` (int): unknown

### get_event_character_list_count

`get_event_character_list_count()`

No. 1193. Returns `int`: chara count. Does nothing in the PC version. Called 1,395 times in Xillia 2.

### get_character_id_from_event_character_list

`get_character_id_from_event_character_list(index)`

No. 1194. Returns `int`: character. Does nothing in the PC version. Called 1,860 times in Xillia 2.

1. `index` (int): index

### get_unique_name_from_event_character_list

`get_unique_name_from_event_character_list(index)`

No. 1195. Returns `int`: unique name. Does nothing in the PC version. Called 4,650 times in Xillia 2.

1. `index` (int): index

### get_chara_def_name_from_event_character_list

`get_chara_def_name_from_event_character_list(index)`

No. 1196. Returns `char *`: name of the character definition. Does nothing in the PC version. Called 3,255 times in Xillia 2.

1. `index` (int): index

### get_type_from_event_character_list

`get_type_from_event_character_list(index)`

No. 1197. Returns `int`: chara type. Does nothing in the PC version. Called 4,650 times in Xillia 2.

1. `index` (int): index

### get_parent_character_id_from_event_character_list

`get_parent_character_id_from_event_character_list(index)`

No. 1198. Returns `int`: character or object it is attached to. Does nothing in the PC version. Called 1,860 times in Xillia 2.

1. `index` (int): index

### get_parent_unique_name_from_event_character_list

`get_parent_unique_name_from_event_character_list(index)`

No. 1199. Returns `int`: parent name. Does nothing in the PC version. Called 2,790 times in Xillia 2.

1. `index` (int): index

### open_event_selection

`open_event_selection(text)`

No. 1200. Does nothing in the PC version. Called 289 times in Xillia 2.

1. `text` (text): text (guess)

### is_open_event_selection

`is_open_event_selection()`

No. 1201. Does nothing in the PC version. Called 1,002 times in Xillia 2.

### get_current_event_selection_id

`get_current_event_selection_id()`

No. 1202. Returns `int`: selection id. Does nothing in the PC version. Called 930 times in Xillia 2.

### get_current_event_scene_id

`get_current_event_scene_id()`

No. 1203. Returns `int`: scene id. Does nothing in the PC version. Called 1,395 times in Xillia 2.

### get_current_event_stream

`get_current_event_stream()`

No. 1204. Returns `char *`. Does nothing in the PC version. Called 930 times in Xillia 2.

### get_selected_event_selection_index

`get_selected_event_selection_index()`

No. 1205. Returns `int`: selection index. Does nothing in the PC version. Called 1,002 times in Xillia 2.

### is_selected_event_selection

`is_selected_event_selection()`

No. 1206. Does nothing in the PC version. Called 537 times in Xillia 2.

### request_close_event_selection

`request_close_event_selection()`

No. 1207. Does nothing in the PC version. Called 537 times in Xillia 2.

### set_current_event_selection_id

`set_current_event_selection_id(selection_id)`

No. 1208. Does nothing in the PC version. Called 1,395 times in Xillia 2.

1. `selection_id` (int): selection id

### get_next_event_selection_id

`get_next_event_selection_id(selection_id, selection_index)`

No. 1209. Returns `int`: next selection id. Does nothing in the PC version. Called 1,395 times in Xillia 2.

1. `selection_id` (int): selection id
2. `selection_index` (int): selection index; often 0

### btl_is_hold_magic_arts_input

`btl_is_hold_magic_arts_input(unit, arts)`

No. 1210. Does nothing in the PC version. Called 139 times in Xillia 2.

1. `unit` (int): unit in the battle (guess); one of [CHARA](#constants-of-chara)
2. `arts` (int): arts (guess)

### load_event_fps_file

`load_event_fps_file()`

No. 1211. Does nothing in the PC version. Called 930 times in Xillia 2.

### is_load_complete_event_fps_file

`is_load_complete_event_fps_file()`

No. 1212. Does nothing in the PC version. Called 930 times in Xillia 2.

### prefech_event_fps_file

`prefech_event_fps_file()`

No. 1213. Does nothing in the PC version. Called 930 times in Xillia 2.

### load_event_character_list_file

`load_event_character_list_file()`

No. 1216. Does nothing in the PC version. Called 930 times in Xillia 2.

### is_load_complete_event_character_list_file

`is_load_complete_event_character_list_file()`

No. 1217. Does nothing in the PC version. Called 930 times in Xillia 2.

### set_event_origin

`set_event_origin(name, pos)`

No. 1218. Does nothing in the PC version. Called 394 times in Xillia 2.

1. `name` (address): name (guess)
2. `pos` (address): address of a position (x, y, z) (guess)

### calculate_event_origin_position

`calculate_event_origin_position(pos1, pos2)`

No. 1219. Does nothing in the PC version. Called 10,883 times in Xillia 2.

1. `pos1` (address): address of a position (x, y, z), filled in by the function
2. `pos2` (address): address of a position (x, y, z)

### calculate_event_origin_rotation

`calculate_event_origin_rotation(rot1, rot2)`

No. 1220. Does nothing in the PC version. Called 8,166 times in Xillia 2.

1. `rot1` (address): address of a rotation (x, y, z), filled in by the function
2. `rot2` (address): address of a rotation (x, y, z)

### get_event_selection_type

`get_event_selection_type(selection_index)`

No. 1221. Does nothing in the PC version. Called 465 times in Xillia 2.

1. `selection_index` (int): selection index (guess)

### get_event_ec_selection_next_index

`get_event_ec_selection_next_index(selection_index)`

No. 1222. Does nothing in the PC version. Called 465 times in Xillia 2.

1. `selection_index` (int): selection index (guess)

### get_transform_id_from_body_parts_id

`get_transform_id_from_body_parts_id(body_parts)`

No. 1223. Returns `u32`: bone or part of the model. Does nothing in the PC version. Called 1,064 times in Xillia 2.

1. `body_parts` (int): body parts; often 1, 16, 2, 4

### get_transform_offset_from_body_parts_id

`get_transform_offset_from_body_parts_id(body_parts, offset)`

No. 1224. Does nothing in the PC version. Called 849 times in Xillia 2.

1. `body_parts` (int): body parts; often 16, 2, 4
2. `offset` (address): address of a shift (x, y, z), filled in by the function

### btl_get_over_limits_cap_frame

`btl_get_over_limits_cap_frame()`

No. 1225. Returns `float`. Does nothing in the PC version. Called 59 times in Xillia 2.

### calculate_parts_add_offset

`calculate_parts_add_offset(arg1, pos1, arg3, pos2)`

No. 1227. Does nothing in the PC version. Called 444 times in Xillia 2.

1. `arg1` (int): unknown
2. `pos1` (address): address of a position (x, y, z) (guess)
3. `arg3` (int): unknown
4. `pos2` (address): address of a position (x, y, z) (guess)

### btl_transform_unit

`btl_transform_unit(arg1, arg2)`

No. 1228. Does nothing in the PC version. Called 4 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 0, 1

### btl_begin_transform

`btl_begin_transform(arg1)`

No. 1229. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)

### btl_end_transform

`btl_end_transform(arg1)`

No. 1230. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)

### get_weapon_flag_from_event_character_list

`get_weapon_flag_from_event_character_list(index)`

No. 1231. Returns `int`: weapon flag. Does nothing in the PC version. Called 930 times in Xillia 2.

1. `index` (int): index

### btl_prefetch_bg

`btl_prefetch_bg(arg1)`

No. 1232. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### btl_get_original_bg

`btl_get_original_bg()`

No. 1233. Does nothing in the PC version. Called once in Xillia 2.

### btl_get_transform_bg

`btl_get_transform_bg()`

No. 1234. Does nothing in the PC version. Called once in Xillia 2.

### btl_exchange_bg

`btl_exchange_bg(arg1, arg2)`

No. 1235. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0, 1

### btl_effect_set_refer_se

`btl_effect_set_refer_se(effect, refer_effect)`

No. 1236. Does nothing in the PC version. Called 213 times in Xillia 2.

1. `effect` (int): effect handle (guess)
2. `refer_effect` (int): refer effect (guess)

### get_current_event_function_name

`get_current_event_function_name()`

No. 1237. Does nothing in the PC version. Called 465 times in Xillia 2.

### get_event_selection_bitflag_by_flag

`get_event_selection_bitflag_by_flag(flag_no)`

No. 1238. Does nothing in the PC version. Called 8,370 times in Xillia 2.

1. `flag_no` (int): number of the flag; often 101, 102, 35, 36, 41, 42

### get_event_selection_bitflag_by_name

`get_event_selection_bitflag_by_name(arg1)`

No. 1239. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (text): unknown

### set_event_selection_bitflag_by_name

`set_event_selection_bitflag_by_name(flag_name, value)`

No. 1241. Does nothing in the PC version. Called 537 times in Xillia 2.

1. `flag_name` (address): flag name
2. `value` (int): new value; often 1

### get_total_event_selection_bitflag_by_name

`get_total_event_selection_bitflag_by_name(arg1)`

No. 1247. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### set_total_event_selection_bitflag_by_name

`set_total_event_selection_bitflag_by_name(arg1, arg2)`

No. 1249. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown

### get_debug_event_selection_bitflag_list_size

`get_debug_event_selection_bitflag_list_size()`

No. 1250. Does nothing in the PC version. Called once in Xillia 2.

### get_debug_event_selection_bitflag_list_key

`get_debug_event_selection_bitflag_list_key(arg1)`

No. 1251. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### btl_set_transform_gauge

`btl_set_transform_gauge(arg1)`

No. 1252. Does nothing in the PC version. Called 5 times in Xillia 2.

1. `arg1` (float): unknown

### btl_get_transform_gauge

`btl_get_transform_gauge()`

No. 1253. Returns `float`. Does nothing in the PC version. Called 347 times in Xillia 2.

### btl_set_transform_level

`btl_set_transform_level(arg1)`

No. 1255. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (int): unknown; often 1, 2, 4

### btl_get_transform_level

`btl_get_transform_level()`

No. 1256. Does nothing in the PC version. Called 426 times in Xillia 2.

### btl_get_transform_level_max

`btl_get_transform_level_max()`

No. 1257. Does nothing in the PC version. Called 118 times in Xillia 2.

### btl_force_transform

`btl_force_transform(unit, arg2)`

No. 1258. Does nothing in the PC version. Called 5 times in Xillia 2.

1. `unit` (int): unit in the battle (guess)
2. `arg2` (int): unknown; often 1, 2, 3, 4

### get_elemental_grow_data_parameter_i

`get_elemental_grow_data_parameter_i(arg1, chara_id, arg3, arg4)`

No. 1259. Does nothing in the PC version. Called 31 times in Xillia 2.

1. `arg1` (int): unknown
2. `chara_id` (int): character (guess)
3. `arg3` (int): unknown; often 0, 1, 10, 11, 2, 3
4. `arg4` (int): unknown; often 0

### get_cat_profile_parameter_i

`get_cat_profile_parameter_i(arg1, arg2, arg3)`

No. 1260. Does nothing in the PC version. Called 15 times in Xillia 2.

1. `arg1` (int): unknown; often 18, 17, 11, 12, 13, 14
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 0

### get_cat_profile_parameter_f

`get_cat_profile_parameter_f(arg1, arg2, arg3)`

No. 1261. Returns `float`. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown; often 19
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 0

### set_cat_profile_parameter_i

`set_cat_profile_parameter_i(arg1, arg2, arg3, arg4)`

No. 1263. Does nothing in the PC version. Called 5 times in Xillia 2.

1. `arg1` (int): unknown; often 17, 11, 9
2. `arg2` (int): unknown
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown; often 0

### set_cat_profile_parameter_f

`set_cat_profile_parameter_f(arg1, arg2, arg3, arg4)`

No. 1264. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; often 20
2. `arg2` (float): unknown
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown; often 0

### get_cat_item_database_parameter_i

`get_cat_item_database_parameter_i(arg1, arg2, arg3)`

No. 1266. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 2
3. `arg3` (int): unknown; often 0

### get_cat_item_database_parameter_s

`get_cat_item_database_parameter_s(arg1, arg2, arg3)`

No. 1267. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 1
3. `arg3` (int): unknown; often 0

### get_cat_database_parameter_s

`get_cat_database_parameter_s(arg1, arg2, arg3)`

No. 1269. Does nothing in the PC version. Called 6 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0, 2, 3
3. `arg3` (int): unknown; often 0

### get_calendar_time

`get_calendar_time(arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)`

No. 1270. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; often 0
2. `arg2` (int): unknown; often 0
3. `arg3` (int): unknown; often 0
4. `arg4` (address): unknown
5. `arg5` (int): unknown; often 0
6. `arg6` (int): unknown; often 0
7. `arg7` (int): unknown; often 0
8. `arg8` (int): unknown; often 0

### begin_cat_dispatch

`begin_cat_dispatch(arg1, arg2)`

No. 1271. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### cancel_cat_dispatch

`cancel_cat_dispatch()`

No. 1272. Does nothing in the PC version. Called once in Xillia 2.

### clear_cat_dispatch

`clear_cat_dispatch()`

No. 1273. Does nothing in the PC version. Called once in Xillia 2.

### load_file

`load_file(id, file_name)`

No. 1274. Does nothing in the PC version. Called 742 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `file_name` (int): name of the file

### unload_file

`unload_file(id, file_name)`

No. 1275. Does nothing in the PC version. Called 1,109 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)
2. `file_name` (int): name of the file

### get_quest_database_parameter_i

`get_quest_database_parameter_i(arg1, arg2, arg3)`

No. 1276. Does nothing in the PC version. Called 17 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 24, 10, 23, 28, 29, 3
3. `arg3` (int): unknown; often 0

### get_quest_database_parameter_s

`get_quest_database_parameter_s(arg1, arg2, arg3)`

No. 1277. Does nothing in the PC version. Called 13 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0, 1, 11, 12, 13, 14
3. `arg3` (int): unknown; often 0

### get_quest_database_parameter_f

`get_quest_database_parameter_f(arg1, arg2, arg3)`

No. 1278. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 19, 20, 21
3. `arg3` (int): unknown; often 0

### get_quest_profile_parameter_i

`get_quest_profile_parameter_i(arg1, arg2)`

No. 1279. Does nothing in the PC version. Called 14 times in Xillia 2.

1. `arg1` (int): unknown; often 4, 5, 8, 10, 11, 12
2. `arg2` (int): unknown; often 0

### set_quest_profile_parameter_i

`set_quest_profile_parameter_i(arg1, arg2, arg3)`

No. 1282. Does nothing in the PC version. Called 6 times in Xillia 2.

1. `arg1` (int): unknown; often 4, 0, 11, 13, 3
2. `arg2` (int): unknown; often 1
3. `arg3` (int): unknown; often 0

### set_quest_profile_parameter_s

`set_quest_profile_parameter_s(arg1, arg2, arg3)`

No. 1283. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; often 9
2. `arg2` (int): unknown
3. `arg3` (int): unknown; often 0

### pre_execute_event_parameter

`pre_execute_event_parameter(arg1)`

No. 1285. Does nothing in the PC version. Called 931 times in Xillia 2.

1. `arg1` (address): unknown

### post_execute_event_parameter

`post_execute_event_parameter(arg1)`

No. 1286. Does nothing in the PC version. Called 466 times in Xillia 2.

1. `arg1` (address): unknown

### set_menu_control_string_tag_parameter

`set_menu_control_string_tag_parameter(arg1, arg2, arg3)`

No. 1287. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown

### get_gadget_id_list_from_regex

`get_gadget_id_list_from_regex(arg1, arg2, arg3)`

No. 1289. Does nothing in the PC version. Called 22 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 256
3. `arg3` (text): unknown

### set_person_with_flex_weapon

`set_person_with_flex_weapon(id, chara_def, x, y, z, dir, arg7)`

No. 1290. Does nothing in the PC version. Called 1,186 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number (guess)
2. `chara_def` (address): name of the character definition (guess); often 777
3. `x` (int): position on the x axis (guess); often 0
4. `y` (int): height (guess); often 10500
5. `z` (int): position on the z axis (guess); often 790
6. `dir` (int): direction (guess); often 180, 0
7. `arg7` (int): unknown; often 0

### party_id_to_friendship_member_id

`party_id_to_friendship_member_id(party_id)`

No. 1291. Does nothing in the PC version. Called 469 times in Xillia 2.

1. `party_id` (int): party member (guess)

### set_friendship_category_value

`set_friendship_category_value(arg1, arg2, arg3)`

No. 1293. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### get_friendship_category_value

`get_friendship_category_value(arg1, arg2)`

No. 1294. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### get_friendship_value

`get_friendship_value(member_id)`

No. 1295. Returns `int`: friendship. Does nothing in the PC version. Called 1,401 times in Xillia 2.

1. `member_id` (int): member id; often 10, 8, 9

### get_friendship_rank

`get_friendship_rank(arg1)`

No. 1296. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### get_friendship_next_rank_rate

`get_friendship_next_rank_rate(arg1)`

No. 1297. Returns `float`. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### reset_dynamics_of_id

`reset_dynamics_of_id(id)`

No. 1298. Does nothing in the PC version. Called 2,712 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number; one of [CHARA](#constants-of-chara)

### get_learn_stack_magic_arts_id

`get_learn_stack_magic_arts_id(arg1, arg2, arg3)`

No. 1308. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (address): unknown

### get_learn_stack_skill_id

`get_learn_stack_skill_id(arg1, arg2, arg3)`

No. 1309. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (address): unknown

### clear_learn_stack_magic_arts_id

`clear_learn_stack_magic_arts_id()`

No. 1310. Does nothing in the PC version. Called once in Xillia 2.

### clear_learn_stack_skill_id

`clear_learn_stack_skill_id()`

No. 1311. Does nothing in the PC version. Called once in Xillia 2.

### get_learn_stack_magic_arts_id_num

`get_learn_stack_magic_arts_id_num()`

No. 1312. Does nothing in the PC version. Called 4 times in Xillia 2.

### get_learn_stack_skill_id_num

`get_learn_stack_skill_id_num()`

No. 1313. Does nothing in the PC version. Called 3 times in Xillia 2.

### get_environment_p

`get_environment_p(arg1, arg2)`

No. 1314. Does nothing in the PC version. Called 18 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown

### set_environment_p

`set_environment_p(arg1, arg2)`

No. 1315. Does nothing in the PC version. Called 18 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown

### check_player_condition_change

`check_player_condition_change(arg1)`

No. 1319. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### cure_player_condition_change

`cure_player_condition_change(arg1)`

No. 1322. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### btl_get_nb_combination_history

`btl_get_nb_combination_history(arg1)`

No. 1323. Does nothing in the PC version. Called 50 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)

### btl_get_combination_history

`btl_get_combination_history(arg1, arg2)`

No. 1324. Does nothing in the PC version. Called 51 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown

### order_quest

`order_quest(arg1)`

No. 1326. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### cancel_quest

`cancel_quest(arg1)`

No. 1327. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### clear_quest

`clear_quest(arg1)`

No. 1329. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### btl_set_release_transform

`btl_set_release_transform(arg1)`

No. 1333. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 1

### get_character_id_from_message_data

`get_character_id_from_message_data(message_id)`

No. 1334. Called 176 times in Xillia 2.

1. `message_id` (text): text or number of the message

### is_order_quest

`is_order_quest(arg1, arg2)`

No. 1335. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown

### skip_attachment_parts_animation

`skip_attachment_parts_animation(arg1, arg2, arg3, arg4)`

No. 1336. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (text): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown; often 1

### get_menu_gadget_param_f

`get_menu_gadget_param_f(arg1, arg2)`

No. 1338. Returns `float`. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0

### set_event_effect_camera_cut

`set_event_effect_camera_cut(3e4c)`

No. 1339. Does nothing in the PC version. Called 840 times in Xillia 2.

1. `3e4c` (int): 3e4c (guess)

### is_event_effect_force_input_wait_message

`is_event_effect_force_input_wait_message()`

No. 1340. Does nothing in the PC version. Called 366 times in Xillia 2.

### event_se4_load

`event_se4_load(event_id)`

No. 1341. Called 465 times in Xillia 2.

1. `event_id` (int): event id (guess)

### get_debug_event_parameter_id_num

`get_debug_event_parameter_id_num()`

No. 1344. Does nothing in the PC version. Called once in Xillia 2.

### get_debug_event_parameter_id

`get_debug_event_parameter_id(arg1)`

No. 1345. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### set_message_window_enable_input

`set_message_window_enable_input(arg1)`

No. 1346. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### change_from_parallel_map

`change_from_parallel_map(arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)`

No. 1347. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown; often 10
3. `arg3` (int): unknown; often 0
4. `arg4` (int): unknown; often 10
5. `arg5` (int): unknown; often 0
6. `arg6` (float): unknown
7. `arg7` (int): unknown; often 0
8. `arg8` (int): unknown; often 0

### set_encount_effect_bg

`set_encount_effect_bg(arg1)`

No. 1348. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (text): unknown

### change_to_parallel_map_effect

`change_to_parallel_map_effect(arg1)`

No. 1349. Does nothing in the PC version. Called 24 times in Xillia 2.

1. `arg1` (float): unknown

### change_from_parallel_map_effect

`change_from_parallel_map_effect(arg1, arg2, arg3)`

No. 1350. Does nothing in the PC version. Called 24 times in Xillia 2.

1. `arg1` (float): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### btl_get_magic_arts_flex_weapon

`btl_get_magic_arts_flex_weapon(arts)`

No. 1351. Does nothing in the PC version. Called 177 times in Xillia 2.

1. `arts` (int): arts (guess)

### get_npc_id_list_from_regex

`get_npc_id_list_from_regex(ids, max, pattern)`

No. 1352. Does nothing in the PC version. Called 465 times in Xillia 2.

1. `ids` (address): ids (guess)
2. `max` (int): highest value (guess); often 128
3. `pattern` (text): pattern (guess)

### subtitle

`subtitle(arg1, arg2, arg3, arg4, arg5, arg6)`

No. 1353. Does nothing in the PC version. Called 104 times in Xillia 2.

1. `arg1` (text): unknown
2. `arg2` (text): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown
5. `arg5` (int): unknown
6. `arg6` (int): unknown

### get_event_selection_time_limit

`get_event_selection_time_limit(arg1)`

No. 1355. Returns `float`. Does nothing in the PC version. Called 217 times in Xillia 2.

1. `arg1` (text): unknown

### get_current_event_se4

`get_current_event_se4()`

No. 1356. Does nothing in the PC version. Called 1,395 times in Xillia 2.

### stack_clear_destroy_gigant_quest_id

`stack_clear_destroy_gigant_quest_id(arg1, arg2)`

No. 1357. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 64

### get_map_link_list_data_from_id

`get_map_link_list_data_from_id(arg1)`

No. 1358. Returns `void *`. Does nothing in the PC version. Called 58 times in Xillia 2.

1. `arg1` (text): unknown

### register_remain_parallel_map_effect

`register_remain_parallel_map_effect(id)`

No. 1361. Does nothing in the PC version. Called 23 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number (guess)

### get_debug_event_list_episode_num

`get_debug_event_list_episode_num()`

No. 1362. Does nothing in the PC version. Called 2 times in Xillia 2.

### get_debug_event_list_episode_id

`get_debug_event_list_episode_id(arg1)`

No. 1363. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (int): unknown

### stack_debug_event_list_episode

`stack_debug_event_list_episode(arg1)`

No. 1364. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### remove_debug_event_list_episode

`remove_debug_event_list_episode(arg1)`

No. 1365. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### get_shop_build_database_parameter_i

`get_shop_build_database_parameter_i(arg1, arg2, arg3)`

No. 1366. Does nothing in the PC version. Called 5 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0, 1, 2, 3, 4
3. `arg3` (int): unknown; often 0

### update_shop_build_list

`update_shop_build_list(arg1, arg2, arg3, arg4)`

No. 1368. Does nothing in the PC version. Called 6 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0, 1, 2, 3, 4
3. `arg3` (int): unknown
4. `arg4` (int): unknown

### regex_strcmp

`regex_strcmp(arg1, arg2)`

No. 1369. Does nothing in the PC version. Called 12 times in Xillia 2.

1. `arg1` (text): unknown
2. `arg2` (text): unknown

### set_new_item_flag

`set_new_item_flag(arg1, arg2)`

No. 1370. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0

### is_new_item_flag

`is_new_item_flag(arg1)`

No. 1371. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### attach_file_with_extension

`attach_file_with_extension(id, file_name, extension)`

No. 1372. Does nothing in the PC version. Called 930 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number (guess)
2. `file_name` (text): name of the file (guess)
3. `extension` (text): file name ending (guess)

### open_ec_information

`open_ec_information(arg1, arg2)`

No. 1373. Does nothing in the PC version. Called 465 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (float): unknown

### close_ec_information

`close_ec_information(arg1)`

No. 1374. Does nothing in the PC version. Called 465 times in Xillia 2.

1. `arg1` (float): unknown

### btl_set_restrain

`btl_set_restrain(arg1, arg2)`

No. 1376. Does nothing in the PC version. Called 22 times in Xillia 2.

1. `arg1` (int): unknown; often 9, 6, 8, 7
2. `arg2` (int): unknown; often 1, 0

### update_pc_model_reserve_files

`update_pc_model_reserve_files()`

No. 1377. Does nothing in the PC version. Called 2 times in Xillia 2.

### ghs_sound_open

`ghs_sound_open(arg1, arg2)`

No. 1380. Does nothing in the PC version. Called 93 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 6, 2, 21, 5, 4
2. `arg2` (int): unknown; often 0, 110, 150, 40, 120, 10

### ghs_sound_close

`ghs_sound_close(arg1, arg2)`

No. 1381. Does nothing in the PC version. Called 67 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 2, 21, 6, 5, 15
2. `arg2` (int): unknown; often 0, 20, 30, 40, 70, 10

### ghs_sound_me_call

`ghs_sound_me_call(arg1, arg2)`

No. 1382. Does nothing in the PC version. Called 10 times in Xillia 2.

1. `arg1` (int): unknown; often 2, 10, 4, 6
2. `arg2` (int): unknown; often 0, 10, 150, 20, 40, 80

### ghs_sound_other_call

`ghs_sound_other_call(arg1, arg2)`

No. 1383. Does nothing in the PC version. Called 66 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 2, 6, 4, 5, 8
2. `arg2` (int): unknown; often 0, 120, 30

### ghs_sound_answer

`ghs_sound_answer(arg1, arg2)`

No. 1384. Does nothing in the PC version. Called 31 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 2, 5, 6
2. `arg2` (int): unknown; often 0, 180, 20

### ghs_sound_me_hangup

`ghs_sound_me_hangup(arg1, arg2)`

No. 1385. Does nothing in the PC version. Called 53 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 2, 6, 21, 4
2. `arg2` (int): unknown; often 0, 30, 40, 50, 60, 10

### ghs_sound_other_hungup

`ghs_sound_other_hungup(arg1, arg2)`

No. 1386. Does nothing in the PC version. Called 37 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 2, 6
2. `arg2` (int): unknown; often 0, 30

### ghs_sound_set_silent

`ghs_sound_set_silent(arg1, arg2)`

No. 1387. Does nothing in the PC version. Called 13 times in Xillia 2.

1. `arg1` (int): unknown; often 6, 10, 5
2. `arg2` (int): unknown; often 1

### clear_debug_event_selection_bitflag

`clear_debug_event_selection_bitflag(arg1)`

No. 1388. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown

### set_party_order_fix

`set_party_order_fix(arg1, arg2)`

No. 1389. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### is_party_order_fix

`is_party_order_fix(arg1)`

No. 1390. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### ghs_sound_set_volume

`ghs_sound_set_volume(arg1, arg2)`

No. 1391. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; often 2
2. `arg2` (float): unknown

### ghs_sound_incoming_mail

`ghs_sound_incoming_mail(arg1, arg2)`

No. 1393. Does nothing in the PC version. Called 14 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 5, 6, 2, 7
2. `arg2` (int): unknown; often 0, 30

### ghs_sound_send_mail

`ghs_sound_send_mail(arg1, arg2)`

No. 1394. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown; often 2, 21
2. `arg2` (int): unknown; often 160, 320

### is_ec_information_working

`is_ec_information_working()`

No. 1395. Does nothing in the PC version. Called 465 times in Xillia 2.

### get_current_event_ec_block_party_id

`get_current_event_ec_block_party_id()`

No. 1396. Does nothing in the PC version. Called 465 times in Xillia 2.

### subtitle_final

`subtitle_final(arg1, arg2, arg3, arg4, arg5, arg6, arg7)`

No. 1397. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown
5. `arg5` (int): unknown
6. `arg6` (int): unknown
7. `arg7` (int): unknown

### get_next_transform_chara_def

`get_next_transform_chara_def(id, text, size)`

No. 1399. Does nothing in the PC version. Called 930 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number (guess); often 9
2. `text` (text): text (guess)
3. `size` (int): size in bytes (guess); often 64

### minigame_reset_deck

`minigame_reset_deck(arg1, arg2)`

No. 1400. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (int): unknown; often 2

### minigame_deal_card

`minigame_deal_card(4d)`

No. 1401. Does nothing in the PC version. Called 4 times in Xillia 2.

1. `4d` (address): 4d (guess)

### minigame_deal_card_cheat

`minigame_deal_card_cheat(4d, arg2)`

No. 1402. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `4d` (address): 4d (guess)
2. `arg2` (int): unknown; often 1008

### minigame_undeal_card_cheat

`minigame_undeal_card_cheat(arg1, arg2)`

No. 1403. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (int): unknown

### minigame_poker_check_hand

`minigame_poker_check_hand(arg1)`

No. 1404. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown

### vec_transform_normal

`vec_transform_normal(arg1, arg2, arg3)`

No. 1405. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (address): unknown
3. `arg3` (address): unknown

### new_render_string

`new_render_string()`

No. 1406. Does nothing in the PC version. Called 111 times in Xillia 2.

### delete_render_string

`delete_render_string(render_string)`

No. 1407. Does nothing in the PC version. Called 111 times in Xillia 2.

1. `render_string` (int): handle of the text on the screen (guess)

### set_render_string_parameter_integer

`set_render_string_parameter_integer(render_string, param, value)`

No. 1408. Does nothing in the PC version. Called 294 times in Xillia 2.

1. `render_string` (int): handle of the text on the screen (guess)
2. `param` (int): number of the setting (guess); often 2, 8, 3, 5, 6, 4
3. `value` (int): new value (guess); often 1, 8

### set_render_string_parameter_float

`set_render_string_parameter_float(arg1, arg2, arg3)`

No. 1409. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 8194
3. `arg3` (type unknown): unknown

### set_render_string_parameter_string

`set_render_string_parameter_string(render_string, param, text)`

No. 1410. Does nothing in the PC version. Called 132 times in Xillia 2.

1. `render_string` (int): handle of the text on the screen (guess)
2. `param` (int): number of the setting (guess); often 12289
3. `text` (text): text (guess)

### get_repayment_reward_stack_num

`get_repayment_reward_stack_num()`

No. 1412. Does nothing in the PC version. Called 3 times in Xillia 2.

### get_repayment_reward_stack

`get_repayment_reward_stack(arg1, arg2, arg3)`

No. 1413. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (address): unknown

### clear_repayment_reward_stack

`clear_repayment_reward_stack()`

No. 1414. Does nothing in the PC version. Called once in Xillia 2.

### set_render_string_parameter_color

`set_render_string_parameter_color(render_string, param, color)`

No. 1415. Does nothing in the PC version. Called 471 times in Xillia 2.

1. `render_string` (int): handle of the text on the screen (guess)
2. `param` (int): number of the setting (guess); often 16388, 16385, 16387
3. `color` (address): address of a color (r, g, b, a) (guess)

### set_render_string_parameter_vector2

`set_render_string_parameter_vector2(render_string, param, vec)`

No. 1416. Does nothing in the PC version. Called 352 times in Xillia 2.

1. `render_string` (int): handle of the text on the screen (guess)
2. `param` (int): number of the setting (guess); often 20482, 20481
3. `vec` (address): address of a vector (x, y, z) (guess)

### set_render_string_parameter_boolean

`set_render_string_parameter_boolean(render_string, param, enable)`

No. 1417. Does nothing in the PC version. Called 416 times in Xillia 2.

1. `render_string` (int): handle of the text on the screen (guess)
2. `param` (int): number of the setting (guess); often 4097, 4098, 4099, 4101, 4102, 4103
3. `enable` (int): 1 on, 0 off (guess); often 1, 0

### mount_dlc_tox1

`mount_dlc_tox1()`

No. 1423. Does nothing in the PC version. Called 5 times in Xillia 2.

### initialize_dlc

`initialize_dlc()`

No. 1425. Does nothing in the PC version. Called 5 times in Xillia 2.

### get_bit_count

`get_bit_count(value)`

No. 1426. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `value` (int): new value (guess)

### get_scenario_event_time

`get_scenario_event_time()`

No. 1427. Returns `float`. Does nothing in the PC version. Called 930 times in Xillia 2.

### btl_set_unlimited_ac

`btl_set_unlimited_ac(arg1, arg2, arg3)`

No. 1428. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 1
3. `arg3` (float): unknown

### check_old_save_data

`check_old_save_data()`

No. 1429. Does nothing in the PC version. Called 2 times in Xillia 2.

### play_menu_loop_se

`play_menu_loop_se(arg1)`

No. 1430. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown

### stop_menu_loop_se

`stop_menu_loop_se(arg1)`

No. 1431. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown

### is_play_menu_loop_se

`is_play_menu_loop_se()`

No. 1432. Does nothing in the PC version. Called once in Xillia 2.

### ghs_sound_me_answer

`ghs_sound_me_answer(arg1, arg2)`

No. 1433. Does nothing in the PC version. Called 36 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 2, 6, 4, 8
2. `arg2` (int): unknown; often 0, 20, 10, 30, 15, 40

### ghs_sound_other_answer

`ghs_sound_other_answer(arg1, arg2)`

No. 1434. Does nothing in the PC version. Called 6 times in Xillia 2.

1. `arg1` (int): unknown; often 10, 2, 4
2. `arg2` (int): unknown; often 0, 100, 25, 5

### ghs_sound_stop_all

`ghs_sound_stop_all(arg1, arg2)`

No. 1435. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown; often 10
2. `arg2` (int): unknown; often 0, 12

### btl_is_transform

`btl_is_transform(party_id)`

No. 1436. Does nothing in the PC version. Called 293 times in Xillia 2.

1. `party_id` (int): party member (guess); often 1

### btl_damage_reverse

`btl_damage_reverse()`

No. 1437. Does nothing in the PC version. Called once in Xillia 2.

### btl_set_disable_item

`btl_set_disable_item(arg1)`

No. 1438. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 1

### get_player_magic_arts_extend

`get_player_magic_arts_extend(arg1, arg2)`

No. 1439. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### get_player_magic_arts_extend_level

`get_player_magic_arts_extend_level(arg1, arg2)`

No. 1440. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### set_player_magic_arts_extend_level

`set_player_magic_arts_extend_level(arg1, arg2, arg3)`

No. 1441. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### get_player_magic_arts_extend_id

`get_player_magic_arts_extend_id(chara_id, arts, arg3)`

No. 1442. Does nothing in the PC version. Called 6 times in Xillia 2.

1. `chara_id` (int): character (guess)
2. `arts` (int): arts (guess)
3. `arg3` (int): unknown; often 0, 1, 2, 3

### get_player_magic_arts_extend_parameter

`get_player_magic_arts_extend_parameter(arg1, arts, arg3)`

No. 1443. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (int): unknown
2. `arts` (int): arts (guess)
3. `arg3` (int): unknown

### to_upper

`to_upper(text)`

No. 1444. Does nothing in the PC version. Called 465 times in Xillia 2.

1. `text` (address): text, filled in by the function

### find_cook_item_id_by_name_label

`find_cook_item_id_by_name_label(arg1, arg2, arg3)`

No. 1445. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (text): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown; often 12

### find_split_string_list

`find_split_string_list(arg1, arg2)`

No. 1446. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (type unknown): unknown

### btl_set_witch_craft

`btl_set_witch_craft(arg1, arg2)`

No. 1447. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (float): unknown

### get_npc_num

`get_npc_num()`

No. 1448. Does nothing in the PC version. Called once in Xillia 2.

### get_npc_from_index

`get_npc_from_index(arg1)`

No. 1449. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### set_category_item_num_debug

`set_category_item_num_debug(arg1, arg2)`

No. 1450. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown

### get_debug_bitflag_filter_num

`get_debug_bitflag_filter_num()`

No. 1451. Does nothing in the PC version. Called once in Xillia 2.

### get_debug_bitflag_filter

`get_debug_bitflag_filter(arg1, arg2, arg3)`

No. 1452. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (text): unknown
3. `arg3` (int): unknown; often 128, 64

### get_quest_database_data_id_from_label

`get_quest_database_data_id_from_label(arg1)`

No. 1453. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown

### btl_is_invalid_flex_weapon

`btl_is_invalid_flex_weapon(unit, arg2)`

No. 1454. Does nothing in the PC version. Called 245 times in Xillia 2.

1. `unit` (int): unit in the battle (guess); one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 2

### btl_search_mystic_attack

`btl_search_mystic_attack(unit)`

No. 1455. Does nothing in the PC version. Called 285 times in Xillia 2.

1. `unit` (int): unit in the battle (guess); one of [CHARA](#constants-of-chara)

### boot_menu_grow_system

`boot_menu_grow_system(arg1)`

No. 1456. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### get_level_adjust_parameter_integer

`get_level_adjust_parameter_integer(selected, arg2)`

No. 1457. Does nothing in the PC version. Called 23 times in Xillia 2.

1. `selected` (int): selected (guess); often 0
2. `arg2` (int): unknown; often 1, 2, 6, 7, 3, 4

### get_level_adjust_parameter_string

`get_level_adjust_parameter_string(arg1, arg2)`

No. 1458. Does nothing in the PC version. Called 6 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0

### set_level_adjust_parameter_integer

`set_level_adjust_parameter_integer(arg1, arg2, arg3)`

No. 1459. Does nothing in the PC version. Called 14 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 1, 2, 7
3. `arg3` (int): unknown

### btl_get_damage_reverse_count

`btl_get_damage_reverse_count()`

No. 1460. Does nothing in the PC version. Called 3 times in Xillia 2.

### btl_prefetch_transform_model

`btl_prefetch_transform_model(arg1)`

No. 1462. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)

### music_play_delay

`music_play_delay(music_name, volume, frames, delay)`

No. 1466. Does nothing in the PC version. Called 187 times in Xillia 2.

1. `music_name` (text): name of the music (guess)
2. `volume` (float): volume (guess)
3. `frames` (int): duration in frames (guess); often 0
4. `delay` (int): frames to wait before (guess); often 70

### music_stop_delay

`music_stop_delay(frames, delay)`

No. 1467. Does nothing in the PC version. Called 179 times in Xillia 2.

1. `frames` (int): duration in frames (guess)
2. `delay` (int): frames to wait before (guess)

### music_fade_delay

`music_fade_delay(volume, frames, delay)`

No. 1468. Does nothing in the PC version. Called 130 times in Xillia 2.

1. `volume` (float): volume (guess)
2. `frames` (int): duration in frames (guess)
3. `delay` (int): frames to wait before (guess)

### collect_download_contents_contain_grade_shop

`collect_download_contents_contain_grade_shop(arg1, arg2, arg3)`

No. 1469. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (int): unknown; often 400

### get_cat_data_id_from_label

`get_cat_data_id_from_label(arg1)`

No. 1470. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (address): unknown

### get_script_time

`get_script_time(arg1)`

No. 1471. Does nothing in the PC version. Called 277 times in Xillia 2.

1. `arg1` (address): unknown

### set_script_time

`set_script_time(arg1)`

No. 1472. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (address): unknown

### is_exist_elemental_grow_data

`is_exist_elemental_grow_data(arg1, arg2)`

No. 1473. Does nothing in the PC version. Called 8 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 1, 2, 3, 4, 5
2. `arg2` (int): unknown

### get_last_encount_symbol_id

`get_last_encount_symbol_id(arg1)`

No. 1474. Does nothing in the PC version. Called 39 times in Xillia 2.

1. `arg1` (int): unknown

### btl_set_keep_transform

`btl_set_keep_transform(arg1)`

No. 1475. Does nothing in the PC version. Called 9 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 1

### get_menu_magic_arts_link_arts_id

`get_menu_magic_arts_link_arts_id(arg1, arg2)`

No. 1476. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### mute_se_all

`mute_se_all(arg1, arg2)`

No. 1477. Does nothing in the PC version. Called 3 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown

### stop_se_all

`stop_se_all(arg1)`

No. 1478. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown

### get_scenario_flag

`get_scenario_flag()`

No. 1479. Called 353 times in Xillia 2.

### make_scenario_flag

`make_scenario_flag(arg1, arg2)`

No. 1480. Does nothing in the PC version. Called 353 times in Xillia 2.

1. `arg1` (int): unknown; often 380
2. `arg2` (int): unknown; often 25

### boot_menu_equipment

`boot_menu_equipment(arg1)`

No. 1481. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; often 9

### set_level_adjust_special

`set_level_adjust_special(arg1)`

No. 1482. Does nothing in the PC version. Called 120 times in Xillia 2.

1. `arg1` (text): unknown

### find_menu_unit_status_id_by_location_id

`find_menu_unit_status_id_by_location_id(arg1)`

No. 1483. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (text): unknown

### get_current_location_id

`get_current_location_id(arg1, arg2)`

No. 1484. Does nothing in the PC version. Called 5 times in Xillia 2.

1. `arg1` (text): unknown
2. `arg2` (int): unknown; often 16

### check_friendship_greater_support

`check_friendship_greater_support(arg1, arg2)`

No. 1485. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (type unknown): unknown

### get_map_name

`get_map_name(arg1)`

No. 1487. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (type unknown): unknown

### btl_add_extra_ac

`btl_add_extra_ac(arg1, arg2, arg3)`

No. 1488. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (int): unknown; often 3
3. `arg3` (int): unknown; often 2

### footstep_sound_ctrl

`footstep_sound_ctrl(enable)`

No. 1489. Does nothing in the PC version. Called 211 times in Xillia 2.

1. `enable` (int): 1 on, 0 off (guess); often 1, 0

### set_footstep_sound_ctrl

`set_footstep_sound_ctrl(volume)`

No. 1490. Does nothing in the PC version. Called 180 times in Xillia 2.

1. `volume` (float): volume (guess)

### open_map_controller_information

`open_map_controller_information()`

No. 1491. Does nothing in the PC version. Called 2 times in Xillia 2.

### close_controller_information

`close_controller_information()`

No. 1492. Does nothing in the PC version. Called 3 times in Xillia 2.

### is_working_controller_information

`is_working_controller_information()`

No. 1493. Does nothing in the PC version. Called 4 times in Xillia 2.

### btl_set_phalanx

`btl_set_phalanx(arg1, arg2)`

No. 1494. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arg2` (float): unknown

### set_link_history

`set_link_history(arg1, arg2, arg3)`

No. 1495. Does nothing in the PC version. Called 4 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown
3. `arg3` (int): unknown

### get_tips_database_parameter_s

`get_tips_database_parameter_s(arg1, arg2, arg3)`

No. 1498. Does nothing in the PC version. Called 4 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (int): unknown; often 0, 1, 2
3. `arg3` (int): unknown; often 0

### get_environment_rate

`get_environment_rate()`

No. 1501. Returns `float`. Does nothing in the PC version. Called 2 times in Xillia 2.

### get_environment_name0

`get_environment_name0()`

No. 1502. Does nothing in the PC version. Called once in Xillia 2.

### get_environment_name1

`get_environment_name1()`

No. 1503. Does nothing in the PC version. Called once in Xillia 2.

### is_tips_flag

`is_tips_flag(arg1)`

No. 1504. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (type unknown): unknown

### set_tips_flag

`set_tips_flag(arg1, arg2)`

No. 1505. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown

### get_tips_database_collection

`get_tips_database_collection()`

No. 1506. Returns `void *`. Does nothing in the PC version. Called once in Xillia 2.

### get_extend_stack_magic_arts_id

`get_extend_stack_magic_arts_id(arg1, arg2, arg3)`

No. 1507. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (int): unknown
2. `arg2` (address): unknown
3. `arg3` (address): unknown

### clear_extend_stack_magic_arts_id

`clear_extend_stack_magic_arts_id()`

No. 1508. Does nothing in the PC version. Called once in Xillia 2.

### get_extend_stack_magic_arts_id_num

`get_extend_stack_magic_arts_id_num()`

No. 1509. Does nothing in the PC version. Called 4 times in Xillia 2.

### get_event_name

`get_event_name()`

No. 1510. Does nothing in the PC version. Called 72 times in Xillia 2.

### set_event_rank

`set_event_rank(rank)`

No. 1511. Does nothing in the PC version. Called 465 times in Xillia 2.

1. `rank` (int): rank (guess)

### capture_texture

`capture_texture(name)`

No. 1512. Does nothing in the PC version. Called 217 times in Xillia 2.

1. `name` (address): name (guess)

### cancel_capture_texture

`cancel_capture_texture()`

No. 1513. Does nothing in the PC version. Called 465 times in Xillia 2.

### get_failed_quest_stack

`get_failed_quest_stack(arg1)`

No. 1514. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (int): unknown

### get_failed_quest_stack_num

`get_failed_quest_stack_num()`

No. 1515. Does nothing in the PC version. Called once in Xillia 2.

### clear_failed_quest_stack

`clear_failed_quest_stack()`

No. 1516. Does nothing in the PC version. Called once in Xillia 2.

### create_world_map_data_stack

`create_world_map_data_stack()`

No. 1518. Does nothing in the PC version. Called once in Xillia 2.

### destroy_world_map_data_stack

`destroy_world_map_data_stack()`

No. 1519. Does nothing in the PC version. Called once in Xillia 2.

### is_party_top_fix

`is_party_top_fix()`

No. 1520. Does nothing in the PC version. Called once in Xillia 2.

### is_use_dlc_load_done_from_native_load_menu

`is_use_dlc_load_done_from_native_load_menu()`

No. 1521. Does nothing in the PC version. Called 5 times in Xillia 2.

### set_chapter_information_hide

`set_chapter_information_hide(arg1)`

No. 1522. Does nothing in the PC version. Called 4 times in Xillia 2.

1. `arg1` (int): unknown; often 0, 1

### is_chapter_information_working

`is_chapter_information_working()`

No. 1523. Does nothing in the PC version. Called 2 times in Xillia 2.

### get_npc_motion_def

`get_npc_motion_def(arg1)`

No. 1524. Does nothing in the PC version. Called 13 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)

### get_attachment_default_color_from_item_id

`get_attachment_default_color_from_item_id(color, arg2, arg3, arg4)`

No. 1526. Does nothing in the PC version. Called 4 times in Xillia 2.

1. `color` (address): address of a color (r, g, b, a) (guess)
2. `arg2` (type unknown): unknown
3. `arg3` (int): unknown
4. `arg4` (int): unknown; often 0

### get_attachment_default_transform_from_item_id

`get_attachment_default_transform_from_item_id(arg1, arg2, arg3, arg4)`

No. 1527. Does nothing in the PC version. Called 2 times in Xillia 2.

1. `arg1` (address): unknown
2. `arg2` (type unknown): unknown
3. `arg3` (type unknown): unknown
4. `arg4` (int): unknown; often 0

### release_common_string_dictionary_on_event

`release_common_string_dictionary_on_event()`

No. 1528. Does nothing in the PC version. Called 4 times in Xillia 2.

### get_beginner_battle_challenge_count

`get_beginner_battle_challenge_count()`

No. 1529. Does nothing in the PC version. Called 2 times in Xillia 2.

### get_senior_battle_challenge_count

`get_senior_battle_challenge_count()`

No. 1530. Does nothing in the PC version. Called 2 times in Xillia 2.

### btl_have_ability_magic_arts

`btl_have_ability_magic_arts(arg1, arts)`

No. 1531. Does nothing in the PC version. Called 59 times in Xillia 2.

1. `arg1` (int): unknown; one of [CHARA](#constants-of-chara)
2. `arts` (int): arts (guess)

### get_prev_transform_chara_def

`get_prev_transform_chara_def(id, text, size)`

No. 1532. Does nothing in the PC version. Called 930 times in Xillia 2.

1. `id` (int): character or object (gadget) by its number (guess); often 9
2. `text` (text): text (guess)
3. `size` (int): size in bytes (guess); often 64

### cancel_event_skip

`cancel_event_skip()`

No. 1533. Does nothing in the PC version. Called 2 times in Xillia 2.

### btl_update_status

`btl_update_status(unit)`

No. 1534. Does nothing in the PC version. Called 6 times in Xillia 2.

1. `unit` (int): unit in the battle (guess)

### btl_clear_bind

`btl_clear_bind()`

No. 1535. Does nothing in the PC version. Called 2 times in Xillia 2.

### get_player_attachment_custom_data

`get_player_attachment_custom_data(arg1, arg2, arg3)`

No. 1536. Does nothing in the PC version. Called once in Xillia 2.

1. `arg1` (type unknown): unknown
2. `arg2` (int): unknown
3. `arg3` (address): unknown

## Other functions

No script calls these.

| No. | Call | |
|---|---|---|
| 15 | `strnicmp(text1, text2, length)` |  |
| 38 | `mtx_transpose(arg1, id)` |  |
| 102 | `set_gadget_independent(arg1, name, arg3, arg4, arg5, arg6)` |  |
| 105 | `btl_effect_is_exist()` | does nothing in the PC version |
| 109 | `btl_effect_set_flag()` | does nothing in the PC version |
| 118 | `get_projection_matrix(arg1)` |  |
| 133 | `gamepad_is_release(pad, button)` |  |
| 144 | `get_camera_name()` |  |
| 145 | `get_environment(arg1)` |  |
| 179 | `get_camera_motion_time(abs)` |  |
| 180 | `get_camera_motion_totaltime(abs)` |  |
| 207 | `is_original_gadget(id)` |  |
| 208 | `is_parent_gadget(id)` |  |
| 244 | `set_traction_drop_mask(bit, enable)` |  |
| 258 | `set_attachment_animation_time(id, attachment_name, animation_time)` |  |
| 259 | `get_attachment_animation_time(id, attachment_name)` | returns `int`: animation time |
| 281 | `get_visibility(id, transform, arg3)` | returns `int`: is visible |
| 297 | `get_encount_symbol_status(id)` |  |
| 299 | `set_gadget_base_radius(id, znear, zfar)` |  |
| 305 | `get_scenario_character_string_id(system_id, arg2)` |  |
| 306 | `get_scenario_character_number_id(system_id, arg2)` |  |
| 307 | `convert_character_id_number_to_string(character_id_value)` |  |
| 308 | `convert_character_id_string_to_number(character_id_string)` |  |
| 320 | `btl_effect_group_get_param_f(id, arg2)` |  |
| 321 | `btl_effect_group_get_param_p(id, arg2)` |  |
| 323 | `set_event_message_window_input_flag()` | does nothing in the PC version |
| 328 | `set_attachment_scale(id, attachment_name, scale)` |  |
| 341 | `set_game_speed(speed)` |  |
| 353 | `set_message_font_size(id)` |  |
| 356 | `add_configuration_paramater(param, added)` |  |
| 360 | `set_player_status_f()` | does nothing in the PC version |
| 374 | `delete_menu_control()` |  |
| 386 | `set_menu_widget_param_f(widget, param, value)` | does nothing in the PC version |
| 387 | `get_menu_widget_param_s(widget, param)` | returns `int`: depends on argument 2; does nothing in the PC version |
| 388 | `set_menu_widget_param_s(widget, param, value)` | does nothing in the PC version |
| 391 | `disconnect_all_menu_widget()` | does nothing in the PC version |
| 394 | `get_menu_control_param_f(control, type, param)` | returns `int`: depends on argument 3; does nothing in the PC version |
| 396 | `get_menu_control_param_s(control, type, param)` | returns `int`: depends on argument 3; does nothing in the PC version |
| 398 | `get_menu_control_cursor_position()` | does nothing in the PC version |
| 401 | `get_menu_control_environment()` | does nothing in the PC version |
| 402 | `set_menu_control_environment()` | does nothing in the PC version |
| 403 | `get_menu_widget_environment()` | does nothing in the PC version |
| 404 | `set_menu_widget_environment()` | does nothing in the PC version |
| 405 | `get_menu_widget_base_color()` | does nothing in the PC version |
| 410 | `get_menu_widget_param_m(widget, param, value)` | does nothing in the PC version |
| 411 | `set_menu_widget_param_m(widget, param, value)` | does nothing in the PC version |
| 412 | `copy_menu_widget_cordinate()` | does nothing in the PC version |
| 415 | `test_menu_program()` | does nothing in the PC version |
| 416 | `is_menu_widget_visibility()` | does nothing in the PC version |
| 417 | `set_menu_widget_visibility()` | does nothing in the PC version |
| 420 | `get_menu_control_list_element_name()` | does nothing in the PC version |
| 421 | `set_menu_control_list_element_name()` | does nothing in the PC version |
| 422 | `convert_menu_control_list_name_to_index()` | does nothing in the PC version |
| 423 | `get_menu_control_list_element_data()` | does nothing in the PC version |
| 424 | `set_menu_control_list_element_data()` | does nothing in the PC version |
| 425 | `get_menu_control_list_element_transfrom_name()` | does nothing in the PC version |
| 429 | `get_party_max_count()` |  |
| 430 | `set_menu_control_cursor_position()` | does nothing in the PC version |
| 431 | `move_menu_widget_scene()` | does nothing in the PC version |
| 432 | `cancel_move_menu_widget_scene()` | does nothing in the PC version |
| 434 | `cancel_fade_menu_widget_scene()` | does nothing in the PC version |
| 435 | `load_menu_widget_texture()` | does nothing in the PC version |
| 436 | `get_menu_widget_animation_base_color()` | does nothing in the PC version |
| 439 | `is_menu_widget_motion_enable()` | does nothing in the PC version |
| 440 | `get_menu_widget_motion_global_speed()` | does nothing in the PC version |
| 442 | `get_menu_widget_motion_time()` | does nothing in the PC version |
| 446 | `set_player_status_s(party_id, arg2, name)` |  |
| 447 | `add_menu_control_string()` | does nothing in the PC version |
| 449 | `get_menu_control_string_base_color()` | does nothing in the PC version |
| 454 | `off_menu_bit_flag()` | does nothing in the PC version |
| 455 | `is_move_menu_widget_scene()` | does nothing in the PC version |
| 457 | `to_pack_color()` | does nothing in the PC version |
| 458 | `to_unpack_color()` | does nothing in the PC version |
| 469 | `get_menu_definition_render_string()` | does nothing in the PC version |
| 471 | `make_menu_command_string()` | does nothing in the PC version |
| 473 | `get_menu_focus_param_i()` | does nothing in the PC version |
| 475 | `get_menu_focus_param_f()` | does nothing in the PC version |
| 476 | `set_menu_focus_param_f()` | does nothing in the PC version |
| 483 | `add_menu_control_string_by_define()` | does nothing in the PC version |
| 487 | `add_menu_control_string_by_command()` | does nothing in the PC version |
| 491 | `is_menu_widget_visibility_always()` | does nothing in the PC version |
| 493 | `get_menu_widget_motion_time_always()` | does nothing in the PC version |
| 494 | `set_menu_widget_motion_time_always()` | does nothing in the PC version |
| 500 | `vec_dot_xz(arg1, arg2)` |  |
| 508 | `set_menu_environment_s(param, value)` |  |
| 520 | `get_menu_widget_texture_translate()` | does nothing in the PC version |
| 521 | `set_menu_widget_texture_translate()` | does nothing in the PC version |
| 522 | `get_menu_widget_texture_rotate()` | does nothing in the PC version |
| 523 | `set_menu_widget_texture_rotate()` | does nothing in the PC version |
| 524 | `get_menu_widget_texture_scale()` | does nothing in the PC version |
| 525 | `set_menu_widget_texture_scale()` | does nothing in the PC version |
| 526 | `reset_menu_widget_texture_animation()` | does nothing in the PC version |
| 536 | `btl_set_additional_element(unit, element, rate)` |  |
| 538 | `detach_menu_control_list_adapter()` | does nothing in the PC version |
| 550 | `mtx_normalize_affine()` | does nothing in the PC version |
| 553 | `send_menu_event_input()` | does nothing in the PC version |
| 554 | `send_menu_event_input_by_command()` | does nothing in the PC version |
| 556 | `add_menu_control_string_material_alpha()` | does nothing in the PC version |
| 572 | `btl_camera_get_pos()` | does nothing in the PC version |
| 574 | `btl_camera_get_dist()` | does nothing in the PC version |
| 594 | `get_menu_variable_float()` | does nothing in the PC version |
| 595 | `get_menu_variable_vector2()` | does nothing in the PC version |
| 596 | `get_menu_variable_vector3()` | does nothing in the PC version |
| 597 | `get_menu_variable_color()` | does nothing in the PC version |
| 598 | `get_menu_variable_pack_color()` | does nothing in the PC version |
| 601 | `set_menu_variable_float()` | does nothing in the PC version |
| 602 | `set_menu_variable_vector2()` | does nothing in the PC version |
| 603 | `set_menu_variable_vector3()` | does nothing in the PC version |
| 604 | `set_menu_variable_color()` | does nothing in the PC version |
| 605 | `set_menu_variable_pack_color()` | does nothing in the PC version |
| 612 | `load_menu_widget_definition()` | does nothing in the PC version |
| 613 | `get_menu_widget_primitive_maker_param_i()` | does nothing in the PC version |
| 615 | `get_menu_widget_primitive_maker_param_f()` | does nothing in the PC version |
| 623 | `btl_interface_action_button_create_2d()` | does nothing in the PC version |
| 627 | `get_menu_widget_collision()` | does nothing in the PC version |
| 628 | `set_menu_widget_collision()` | does nothing in the PC version |
| 629 | `check_menu_widget_collision_by_position()` | does nothing in the PC version |
| 630 | `check_menu_widget_collision_by_widget()` | does nothing in the PC version |
| 632 | `gamepad_get_press()` | does nothing in the PC version |
| 633 | `gamepad_get_release()` | does nothing in the PC version |
| 634 | `gamepad_get_repeat()` | does nothing in the PC version |
| 637 | `btl_get_magic_arts_element(arts)` | returns `int`: element |
| 640 | `btl_get_party_hp_rate()` | does nothing in the PC version |
| 654 | `get_user_matrix(id, user_matrix)` |  |
| 661 | `jump_menu_control_focus_delay()` | does nothing in the PC version |
| 666 | `load_menu_file_pack()` | does nothing in the PC version |
| 667 | `unload_menu_file_pack()` | does nothing in the PC version |
| 669 | `get_gadget_update_model_interval()` | does nothing in the PC version |
| 680 | `get_menu_environment_pack_color()` | does nothing in the PC version |
| 692 | `is_menu_widget_exist_material()` | does nothing in the PC version |
| 698 | `get_menu_widget_parts_animation_total_time()` | does nothing in the PC version |
| 699 | `set_menu_widget_parts_animation_range()` | does nothing in the PC version |
| 700 | `clear_menu_widget_parts_animation_range()` | does nothing in the PC version |
| 702 | `debug_message_window(id1, id2)` |  |
| 708 | `get_active_gamepad_index()` | does nothing in the PC version |
| 722 | `convert_menu_world_to_screen()` | does nothing in the PC version |
| 723 | `convert_menu_screen_to_world()` | does nothing in the PC version |
| 730 | `get_growth_model_data_from_node_f()` | does nothing in the PC version |
| 731 | `get_growth_model_data_from_node_s()` | does nothing in the PC version |
| 732 | `get_growth_model_data_from_line_i()` | does nothing in the PC version |
| 733 | `get_growth_model_data_from_line_f()` | does nothing in the PC version |
| 734 | `get_growth_model_data_from_plane_i()` | does nothing in the PC version |
| 737 | `set_growth_status_release_flag()` | does nothing in the PC version |
| 739 | `set_growth_status_orb_param_i()` | does nothing in the PC version |
| 743 | `set_slash_force_glow()` | does nothing in the PC version |
| 763 | `reset_debug_growth_base_parameter()` | does nothing in the PC version |
| 773 | `cancel_fade_menu_gadget_scene()` | does nothing in the PC version |
| 774 | `is_fade_menu_gadget_scene()` | does nothing in the PC version |
| 786 | `get_growth_model_data_from_skill_node_f()` | does nothing in the PC version |
| 787 | `get_growth_model_data_from_skill_node_s()` | does nothing in the PC version |
| 791 | `get_growth_status_previous_enable_orb_sheet()` | does nothing in the PC version |
| 801 | `get_thread_entry()` | does nothing in the PC version |
| 804 | `get_menu_camera_f()` | does nothing in the PC version |
| 806 | `set_environment_terrain_enable()` | does nothing in the PC version |
| 808 | `set_message_window_value(arg1, arg2)` |  |
| 818 | `btl_interface_item_use_disp(item_id)` |  |
| 826 | `swap_key_profile()` | does nothing in the PC version |
| 841 | `quat_direction_to_direction()` | does nothing in the PC version |
| 842 | `mtx_rotation_quaternion()` | does nothing in the PC version |
| 844 | `is_exist_new_shop_build_item()` | does nothing in the PC version |
| 854 | `get_growth_power_data_paramater_f()` | does nothing in the PC version |
| 863 | `set_gadget_light_gradually_rate()` | does nothing in the PC version |
| 874 | `btl_bg_degenerate_color_clear()` | does nothing in the PC version |
| 885 | `clear_all_grade_shop_flag()` | does nothing in the PC version |
| 888 | `clear_all_fame_flag()` | does nothing in the PC version |
| 911 | `boot_menu_quick_save()` |  |
| 914 | `get_hash()` | does nothing in the PC version |
| 922 | `begin_debug_performance_counter()` | does nothing in the PC version |
| 923 | `end_debug_performance_counter()` | does nothing in the PC version |
| 924 | `get_debug_performance_counter()` | does nothing in the PC version |
| 929 | `set_menu_widget_primitive_z_test()` | does nothing in the PC version |
| 936 | `move_menu_gadget_scene()` | does nothing in the PC version |
| 937 | `cancel_move_menu_gadget_scene()` | does nothing in the PC version |
| 938 | `is_move_menu_gadget_scene()` | does nothing in the PC version |
| 940 | `move_menu_gadget_scene_by_position()` | does nothing in the PC version |
| 942 | `btl_fchat_get_flag(flag)` | returns `int`: is set; does nothing in the PC version |
| 943 | `initialize_player_base_parameter(chara_id)` |  |
| 945 | `make_menu_id_from_name()` | does nothing in the PC version |
| 950 | `xpressive_replace()` | does nothing in the PC version |
| 953 | `get_initialize_status_data_table_num()` | does nothing in the PC version |
| 954 | `get_initialize_status_data_table_name()` | does nothing in the PC version |
| 955 | `get_initialize_status_data_table_data_id()` | does nothing in the PC version |
| 964 | `se_move_position()` | does nothing in the PC version |
| 965 | `se_play_gadget()` | does nothing in the PC version |
| 970 | `btl_add_over_limits()` | does nothing in the PC version |
| 979 | `btl_is_ready_unit_all()` | does nothing in the PC version |
| 987 | `get_play_record_parameter_f(record, param, arg3)` | returns `int`: depends on argument 2; does nothing in the PC version |
| 990 | `set_play_record_parameter_f()` | does nothing in the PC version |
| 991 | `set_play_record_parameter_s()` | does nothing in the PC version |
| 1013 | `btl_get_player_unit(index)` | returns `int`: unit in the battle |
| 1019 | `set_battle_music_default()` | does nothing in the PC version |
| 1020 | `set_battle_music_next()` | does nothing in the PC version |
| 1047 | `btl_set_damage_brake_default()` | does nothing in the PC version |
| 1057 | `blur_out()` | does nothing in the PC version |
| 1058 | `blur_in()` | does nothing in the PC version |
| 1090 | `btl_get_enemy_stock()` | does nothing in the PC version |
| 1093 | `get_menu_gadget_param_i(gadget, param)` | returns `int`: depends on argument 2; does nothing in the PC version |
| 1137 | `is_growth_status_grow_up_current_depth()` | does nothing in the PC version |
| 1157 | `set_growth_status_variable_param_i()` | does nothing in the PC version |
| 1171 | `btl_fchat_pause()` | does nothing in the PC version |
| 1172 | `btl_fchat_resume()` | does nothing in the PC version |
| 1190 | `set_gadget_stencil_z_sort_flag()` | does nothing in the PC version |
| 1226 | `get_transform_level_max()` | does nothing in the PC version |
| 1240 | `set_event_selection_bitflag_by_flag()` | does nothing in the PC version |
| 1242 | `get_prev_event_selection_bitflag_by_flag()` | does nothing in the PC version |
| 1243 | `get_prev_event_selection_bitflag_by_name()` | does nothing in the PC version |
| 1244 | `set_prev_event_selection_bitflag_by_flag()` | does nothing in the PC version |
| 1245 | `set_prev_event_selection_bitflag_by_name()` | does nothing in the PC version |
| 1246 | `get_total_event_selection_bitflag_by_flag()` | does nothing in the PC version |
| 1248 | `set_total_event_selection_bitflag_by_flag()` | does nothing in the PC version |
| 1254 | `btl_get_transform_gauge_max()` | does nothing in the PC version |
| 1262 | `get_cat_profile_parameter_s()` | does nothing in the PC version |
| 1265 | `set_cat_profile_parameter_s()` | does nothing in the PC version |
| 1268 | `get_cat_database_parameter_i()` | does nothing in the PC version |
| 1280 | `get_quest_profile_parameter_s()` | does nothing in the PC version |
| 1281 | `get_quest_profile_parameter_f()` | does nothing in the PC version |
| 1284 | `set_quest_profile_parameter_f()` | does nothing in the PC version |
| 1288 | `set_menu_control_string_tag_parameter_by_define()` | does nothing in the PC version |
| 1292 | `add_friendship_value()` | does nothing in the PC version |
| 1299 | `debug_memory_dump()` | does nothing in the PC version |
| 1300 | `get_environment_i()` | does nothing in the PC version |
| 1301 | `get_environment_f()` | does nothing in the PC version |
| 1302 | `get_environment_s()` | does nothing in the PC version |
| 1303 | `get_environment_color()` | does nothing in the PC version |
| 1304 | `set_environment_i()` | does nothing in the PC version |
| 1305 | `set_environment_f()` | does nothing in the PC version |
| 1306 | `set_environment_s()` | does nothing in the PC version |
| 1307 | `set_environment_color()` | does nothing in the PC version |
| 1316 | `get_character_id_string_from_event_character_list()` | does nothing in the PC version |
| 1317 | `check_player_condition_parameter()` | does nothing in the PC version |
| 1318 | `check_player_condition_element()` | does nothing in the PC version |
| 1320 | `cure_player_condition_parameter()` | does nothing in the PC version |
| 1321 | `cure_player_condition_element()` | does nothing in the PC version |
| 1325 | `is_2d_gadget()` | does nothing in the PC version |
| 1328 | `is_clear_quest()` | does nothing in the PC version |
| 1330 | `get_repayment_reawd()` | does nothing in the PC version |
| 1331 | `get_repayment_reawd_num()` | does nothing in the PC version |
| 1332 | `set_repayment_reawd_get_flag()` | does nothing in the PC version |
| 1337 | `set_menu_gadget_param_f()` | does nothing in the PC version |
| 1342 | `event_se4_is_loaded()` |  |
| 1343 | `is_world_map_change()` | does nothing in the PC version |
| 1354 | `btl_set_damage_gravity_default()` | does nothing in the PC version |
| 1359 | `music_ctrl_off()` | does nothing in the PC version |
| 1360 | `music_ctrl_on()` | does nothing in the PC version |
| 1367 | `get_shop_build_database_parameter_s()` | does nothing in the PC version |
| 1375 | `set_ec_information_hide()` | does nothing in the PC version |
| 1378 | `rt_sound_stop()` | does nothing in the PC version |
| 1379 | `rt_sound_stop_all()` | does nothing in the PC version |
| 1392 | `ghs_sound_set_panpot()` | does nothing in the PC version |
| 1398 | `get_current_transform_chara_def()` | does nothing in the PC version |
| 1411 | `boot_repayment()` | does nothing in the PC version |
| 1418 | `get_render_string_parameter_integer()` | does nothing in the PC version |
| 1419 | `get_render_string_parameter_boolean()` | does nothing in the PC version |
| 1420 | `get_render_string_parameter_float()` | does nothing in the PC version |
| 1421 | `get_render_string_parameter_color()` | does nothing in the PC version |
| 1422 | `get_render_string_parameter_vector2()` | does nothing in the PC version |
| 1424 | `mount_dlc_tox2()` | does nothing in the PC version |
| 1461 | `btl_camera_get_fov()` | does nothing in the PC version |
| 1463 | `btl_get_nb_encounter_group()` | does nothing in the PC version |
| 1464 | `btl_effect_get_color_pattern_value()` | does nothing in the PC version |
| 1465 | `btl_effect_get_glow_color_pattern_value()` | does nothing in the PC version |
| 1486 | `boot_menu_world_map(map_name)` |  |
| 1496 | `get_link_history()` | does nothing in the PC version |
| 1497 | `get_tips_database_parameter_i()` | does nothing in the PC version |
| 1499 | `is_tips_new_flag()` | does nothing in the PC version |
| 1500 | `set_tips_new_flag()` | does nothing in the PC version |
| 1517 | `btl_set_skill_enable(unit, skill, enable)` | does nothing in the PC version |
| 1525 | `clear_request_environment()` | does nothing in the PC version |

## Constants

Longer lists are in `hosts/xillia_constants.txt`.

### Constants of ACTINFO

`MAP_ACTINFO_NONE` = 0, `MAP_ACTINFO_IN` = 1, `MAP_ACTINFO_OUT` = 2, `MAP_ACTINFO_TALK` = 3, `MAP_ACTINFO_CLIMB` = 4, `MAP_ACTINFO_FALL` = 5, `MAP_ACTINFO_FALL_LADDER` = 6, `MAP_ACTINFO_SQUAT` = 7, `MAP_ACTINFO_CHECK` = 8, `MAP_ACTINFO_TRACTION` = 9, `MAP_ACTINFO_DIG` = 10, `MAP_ACTINFO_RIDE` = 11, `MAP_ACTINFO_WARP` = 12, `MAP_ACTINFO_GO` = 13, `MAP_ACTINFO_PUSH` = 14, `MAP_ACTINFO_PULL` = 15, `MAP_ACTINFO_SAVE` = 16, `MAP_ACTINFO_OPEN` = 17, `MAP_ACTINFO_TO_THREE_FLOOR` = 18, `MAP_ACTINFO_TO_TWO_FLOOR` = 19, `MAP_ACTINFO_TO_ONE_FLOOR` = 20, `MAP_ACTINFO_TO_ONE_BASEMENT` = 21

### Constants of ACTION_BUTTON

`BTL_IF_ACTION_BUTTON_TYPE_BUTTON_PUSH_RUSH` = 0, `BTL_IF_ACTION_BUTTON_TYPE_BUTTON_PUSH_ONCE` = 1, `BTL_IF_ACTION_BUTTON_TYPE_BUTTON_PUSH_REPEAT` = 2, `BTL_IF_ACTION_BUTTON_TYPE_STICK_SPIN` = 3, `BTL_IF_ACTION_BUTTON_TYPE_STICK_SHIFT_LR` = 4, `BTL_IF_ACTION_BUTTON_TYPE_STICK_SHIFT_UDLR` = 5

### Constants of ANALOG

`ANALOG_ID_LEFT_PRESS_X` = 0, `ANALOG_ID_LEFT_PRESS_Y` = 1, `ANALOG_ID_LEFT_STICK_X` = 2, `ANALOG_ID_LEFT_STICK_Y` = 3, `ANALOG_ID_RIGHT_PRESS_UP` = 4, `ANALOG_ID_RIGHT_PRESS_DOWN` = 5, `ANALOG_ID_RIGHT_PRESS_LEFT` = 6, `ANALOG_ID_RIGHT_PRESS_RIGHT` = 7, `ANALOG_ID_RIGHT_STICK_X` = 8, `ANALOG_ID_RIGHT_STICK_Y` = 9, `ANALOG_ID_LEFT_1` = 10, `ANALOG_ID_LEFT_2` = 11, `ANALOG_ID_RIGHT_1` = 12, `ANALOG_ID_RIGHT_2` = 13

### Constants of ARTS

`BTL_MA_PC_JUR_N_00` = 1, `BTL_MA_PC_JUR_N_01` = 2, `BTL_MA_PC_JUR_N_02` = 3, `BTL_MA_PC_JUR_N_03` = 4, `BTL_MA_PC_JUR_N_04` = 5, `BTL_MA_PC_JUR_N_05` = 6, `BTL_MA_PC_JUR_N_06` = 7, `BTL_MA_PC_JUR_N_07` = 8, `BTL_MA_PC_JUR_N_08` = 9, `BTL_MA_PC_JUR_N_09` = 10, `BTL_MA_PC_JUR_S_00` = 11, `BTL_MA_PC_JUR_S_01` = 12, `BTL_MA_PC_JUR_A_00` = 13, `BTL_MA_PC_JUR_A_01` = 14, `BTL_MA_PC_JUR_A_02` = 15, `BTL_MA_PC_JUR_A_03` = 16, `BTL_MA_PC_JUR_A_04` = 17, `BTL_MA_PC_JUR_A_05` = 18, `BTL_MA_PC_JUR_A_06` = 19, `BTL_MA_PC_JUR_A_07` = 20, `BTL_MA_PC_JUR_A_08` = 21, `BTL_MA_PC_JUR_A_09` = 22, `BTL_MA_PC_JUR_A_10` = 23, `BTL_MA_PC_JUR_A_11` = 24, `BTL_MA_PC_JUR_A_12` = 25, `BTL_MA_PC_JUR_A_13` = 26, `BTL_MA_PC_JUR_A_15` = 28, `BTL_MA_PC_JUR_A_16` = 29, `BTL_MA_PC_JUR_A_18` = 31, `BTL_MA_PC_JUR_A_19` = 32, `BTL_MA_PC_JUR_A_20` = 33, `BTL_MA_PC_JUR_A_21` = 34, `BTL_MA_PC_MIR_N_00` = 35, `BTL_MA_PC_MIR_N_01` = 36, `BTL_MA_PC_MIR_N_02` = 37, `BTL_MA_PC_MIR_N_03` = 38, `BTL_MA_PC_MIR_N_04` = 39, `BTL_MA_PC_MIR_N_05` = 40, `BTL_MA_PC_MIR_N_06` = 41, `BTL_MA_PC_MIR_N_07` = 42 and 1094 more

### Constants of ARTS_KIND

`BTL_MA_KIND_NORMAL` = 0, `BTL_MA_KIND_STRONG` = 1, `BTL_MA_KIND_ARTS` = 2, `BTL_MA_KIND_SPECIAL` = 3, `BTL_MA_KIND_MAGIC_LOW` = 4, `BTL_MA_KIND_MAGIC_MIDDLE` = 5, `BTL_MA_KIND_MAGIC_HIGH` = 6, `BTL_MA_KIND_MAGIC_SPECIAL` = 7, `BTL_MA_KIND_COMBINATION_ARTS` = 8, `BTL_MA_KIND_COMBINATION_MAGIC` = 9, `BTL_MA_KIND_MYSTIC` = 10, `BTL_MA_KIND_SYSTEM_ACTION` = 11, `BTL_MA_KIND_SYSTEM_EFFECT` = 12, `BTL_MA_KIND_ETC` = 13

### Constants of AUTO_ITEM

`BTL_AUTO_ITEM_NONE` = 0, `BTL_AUTO_ITEM_HP_20` = 1, `BTL_AUTO_ITEM_HP_40` = 2, `BTL_AUTO_ITEM_HP_70` = 3, `BTL_AUTO_ITEM_TP_20` = 4, `BTL_AUTO_ITEM_TP_40` = 5, `BTL_AUTO_ITEM_TP_70` = 6, `BTL_AUTO_ITEM_HP_OR_TP_20` = 7, `BTL_AUTO_ITEM_HP_OR_TP_40` = 8, `BTL_AUTO_ITEM_HP_OR_TP_70` = 9, `BTL_AUTO_ITEM_HP_AND_TP_20` = 10, `BTL_AUTO_ITEM_HP_AND_TP_40` = 11, `BTL_AUTO_ITEM_HP_AND_TP_70` = 12, `BTL_AUTO_ITEM_DEAD` = 13, `BTL_AUTO_ITEM_2_MEMBER_HP_20` = 14, `BTL_AUTO_ITEM_2_MEMBER_HP_40` = 15, `BTL_AUTO_ITEM_2_MEMBER_HP_70` = 16, `BTL_AUTO_ITEM_2_MEMBER_TP_20` = 17, `BTL_AUTO_ITEM_2_MEMBER_TP_40` = 18, `BTL_AUTO_ITEM_2_MEMBER_TP_70` = 19, `BTL_AUTO_ITEM_2_MEMBER_DEAD` = 20, `BTL_AUTO_ITEM_3_MEMBER_HP_20` = 21, `BTL_AUTO_ITEM_3_MEMBER_HP_40` = 22, `BTL_AUTO_ITEM_3_MEMBER_HP_70` = 23, `BTL_AUTO_ITEM_3_MEMBER_TP_20` = 24, `BTL_AUTO_ITEM_3_MEMBER_TP_40` = 25, `BTL_AUTO_ITEM_3_MEMBER_TP_70` = 26, `BTL_AUTO_ITEM_3_MEMBER_DEAD` = 27, `BTL_AUTO_ITEM_4_MEMBER_HP_20` = 28, `BTL_AUTO_ITEM_4_MEMBER_HP_40` = 29, `BTL_AUTO_ITEM_4_MEMBER_HP_70` = 30, `BTL_AUTO_ITEM_4_MEMBER_TP_20` = 31, `BTL_AUTO_ITEM_4_MEMBER_TP_40` = 32, `BTL_AUTO_ITEM_4_MEMBER_TP_70` = 33, `BTL_AUTO_ITEM_STATE_POISON` = 34, `BTL_AUTO_ITEM_STATE_SEAL_MAGIC_ARTS` = 35, `BTL_AUTO_ITEM_STATE_SEAL_SKILL` = 36, `BTL_AUTO_ITEM_STATE_STONE` = 37, `BTL_AUTO_ITEM_STATE_MENTAL_POISON` = 38, `BTL_AUTO_ITEM_STATE_DISABLE_LINK` = 39 and 12 more

### Constants of AUTO_ITEM_DATA

`AUTO_ITEM_DATA_PARAMATER_ID_NAME` = 0, `AUTO_ITEM_DATA_PARAMATER_ID_EXPLAIN` = 1

### Constants of AUTO_ITEM_SLOT

`AUTO_ITEM_SLOT_PARAMATER_ID_ITEM_ID` = 0, `AUTO_ITEM_SLOT_PARAMATER_ID_AUTO_ITEM_DATA_ID` = 1, `AUTO_ITEM_SLOT_PARAMATER_ID_ITEM_LIMIT_NUM` = 2, `AUTO_ITEM_SLOT_PARAMATER_ID_IS_VALID` = 3

### Constants of BALLOON

`EMOTIONAL_BALLOON_KIND_NONE` = -1, `EMOTIONAL_BALLOON_KIND_SURPRISE` = 0, `EMOTIONAL_BALLOON_KIND_QUESTION` = 1, `EMOTIONAL_BALLOON_KIND_HAPPY` = 2, `EMOTIONAL_BALLOON_KIND_SHY` = 3, `EMOTIONAL_BALLOON_KIND_THINK` = 4, `EMOTIONAL_BALLOON_KIND_DIS` = 5, `EMOTIONAL_BALLOON_KIND_FLASH` = 6, `EMOTIONAL_BALLOON_KIND_SINK` = 7, `EMOTIONAL_BALLOON_KIND_SLEEP` = 8, `EMOTIONAL_BALLOON_KIND_HEART` = 9, `EMOTIONAL_BALLOON_KIND_LAUGH` = 10, `EMOTIONAL_BALLOON_KIND_ANGRY` = 11, `EMOTIONAL_BALLOON_KIND_HURRY` = 12, `EMOTIONAL_BALLOON_KIND_NOTICE` = 13, `EMOTIONAL_BALLOON_KIND_TALK` = 14, `EMOTIONAL_BALLOON_KIND_TALK2` = 15, `EMOTIONAL_BALLOON_KIND_EVENT` = 16, `EMOTIONAL_BALLOON_KIND_SHOP` = 17, `EMOTIONAL_BALLOON_KIND_STRONG` = 18, `EMOTIONAL_BALLOON_KIND_SUBEVENT` = 19, `EMOTIONAL_BALLOON_KIND_TARGET` = 20, `EMOTIONAL_BALLOON_KIND_QUEST` = 21, `EMOTIONAL_BALLOON_KIND_LIMIT_QUEST` = 22

### Constants of BATTLE_BG

`BTL_BG_ALK_000` = 1, `BTL_BG_ARM_000` = 2, `BTL_BG_ARM_002` = 3, `BTL_BG_BIK_000` = 4, `BTL_BG_BTS_000` = 5, `BTL_BG_BUS_000` = 6, `BTL_BG_CAS_000` = 7, `BTL_BG_CAS_001` = 8, `BTL_BG_CAS_003` = 9, `BTL_BG_CCL_000` = 10, `BTL_BG_CCL_001` = 11, `BTL_BG_CHR_000` = 12, `BTL_BG_DAR_000` = 13, `BTL_BG_DAR_002` = 14, `BTL_BG_ELE_000` = 15, `BTL_BG_ELE_001` = 16, `BTL_BG_ELE_002` = 17, `BTL_BG_ELE_004` = 18, `BTL_BG_FNL_000` = 19, `BTL_BG_FNL_004` = 20, `BTL_BG_FNL_005` = 21, `BTL_BG_FOR_000` = 22, `BTL_BG_FOR_001` = 23, `BTL_BG_FRU_000` = 25, `BTL_BG_GRG_000` = 26, `BTL_BG_HOM_000` = 27, `BTL_BG_HOM_001` = 28, `BTL_BG_HOM_002` = 29, `BTL_BG_HOM_003` = 30, `BTL_BG_HOM_005` = 31, `BTL_BG_ILT_000` = 32, `BTL_BG_ILT_001` = 33, `BTL_BG_INS_000` = 34, `BTL_BG_INS_001` = 35, `BTL_BG_INS_002` = 36, `BTL_BG_LAB_000` = 37, `BTL_BG_LAB_001` = 38, `BTL_BG_LSL_000` = 39, `BTL_BG_MNN_000` = 40, `BTL_BG_MOU_000` = 41 and 82 more

### Constants of BATTLE_BOOK

`BATTLE_BOOK_DATA_000` = 1, `BATTLE_BOOK_DATA_001` = 2, `BATTLE_BOOK_DATA_002` = 3, `BATTLE_BOOK_DATA_003` = 4, `BATTLE_BOOK_DATA_004` = 5, `BATTLE_BOOK_DATA_005` = 6, `BATTLE_BOOK_DATA_006` = 7, `BATTLE_BOOK_DATA_007` = 8, `BATTLE_BOOK_DATA_008` = 9, `BATTLE_BOOK_DATA_009` = 10, `BATTLE_BOOK_DATA_010` = 11, `BATTLE_BOOK_DATA_011` = 12, `BATTLE_BOOK_DATA_012` = 13, `BATTLE_BOOK_DATA_013` = 14, `BATTLE_BOOK_DATA_014` = 15, `BATTLE_BOOK_DATA_015` = 16, `BATTLE_BOOK_DATA_016` = 17, `BATTLE_BOOK_DATA_017` = 18, `BATTLE_BOOK_DATA_071` = 19, `BATTLE_BOOK_DATA_072` = 20, `BATTLE_BOOK_DATA_073` = 21, `BATTLE_BOOK_DATA_074` = 22, `BATTLE_BOOK_DATA_075` = 23, `BATTLE_BOOK_DATA_076` = 24, `BATTLE_BOOK_DATA_018` = 25, `BATTLE_BOOK_DATA_019` = 26, `BATTLE_BOOK_DATA_020` = 27, `BATTLE_BOOK_DATA_021` = 28, `BATTLE_BOOK_DATA_022` = 29, `BATTLE_BOOK_DATA_023` = 30, `BATTLE_BOOK_DATA_024` = 31, `BATTLE_BOOK_DATA_025` = 32, `BATTLE_BOOK_DATA_026` = 33, `BATTLE_BOOK_DATA_027` = 34, `BATTLE_BOOK_DATA_028` = 35, `BATTLE_BOOK_DATA_029` = 36, `BATTLE_BOOK_DATA_030` = 37, `BATTLE_BOOK_DATA_031` = 38, `BATTLE_BOOK_DATA_032` = 39, `BATTLE_BOOK_DATA_033` = 40 and 44 more

### Constants of BATTLE_BOOK_DATA

`BATTLE_BOOK_DATA_PARAMETER_ID_TITLE` = 0, `BATTLE_BOOK_DATA_PARAMETER_ID_TEXT` = 1, `BATTLE_BOOK_DATA_PARAMETER_ID_IMAGE` = 2, `BATTLE_BOOK_DATA_PARAMETER_ID_BIT_FLAG` = 3, `BATTLE_BOOK_DATA_PARAMETER_ID_LINE_NUM` = 4, `BATTLE_BOOK_DATA_PARAMETER_ID_WAIT` = 5, `BATTLE_BOOK_DATA_PARAMETER_ID_IMAGE_NUM` = 6

### Constants of BATTLE_STATE

`BTL_STATE_WAIT` = 0, `BTL_STATE_ENCOUNTER` = 1, `BTL_STATE_ENGAGE` = 2, `BTL_STATE_BATTLE` = 3, `BTL_STATE_WIN` = 4, `BTL_STATE_LOSE` = 5, `BTL_STATE_ESCAPE` = 6, `BTL_STATE_MENU` = 7, `BTL_STATE_ZOOM` = 8, `BTL_STATE_TARGET` = 9, `BTL_STATE_EVENT` = 10, `BTL_STATE_ABORT` = 11

### Constants of BUTTON

`BUTTON_ID_LEFT_PRESS_UP` = 0, `BUTTON_ID_LEFT_PRESS_DOWN` = 1, `BUTTON_ID_LEFT_PRESS_LEFT` = 2, `BUTTON_ID_LEFT_PRESS_RIGHT` = 3, `BUTTON_ID_LEFT_STICK_UP` = 4, `BUTTON_ID_LEFT_STICK_DOWN` = 5, `BUTTON_ID_LEFT_STICK_LEFT` = 6, `BUTTON_ID_LEFT_STICK_RIGHT` = 7, `BUTTON_ID_RIGHT_PRESS_UP` = 8, `BUTTON_ID_RIGHT_PRESS_DOWN` = 9, `BUTTON_ID_RIGHT_PRESS_LEFT` = 10, `BUTTON_ID_RIGHT_PRESS_RIGHT` = 11, `BUTTON_ID_RIGHT_STICK_UP` = 12, `BUTTON_ID_RIGHT_STICK_DOWN` = 13, `BUTTON_ID_RIGHT_STICK_LEFT` = 14, `BUTTON_ID_RIGHT_STICK_RIGHT` = 15, `BUTTON_ID_LEFT_1` = 16, `BUTTON_ID_LEFT_2` = 17, `BUTTON_ID_LEFT_3` = 18, `BUTTON_ID_RIGHT_1` = 19, `BUTTON_ID_RIGHT_2` = 20, `BUTTON_ID_RIGHT_3` = 21, `BUTTON_ID_START` = 22, `BUTTON_ID_SELECT` = 23, `BUTTON_ID_LEFT_UP` = 24, `BUTTON_ID_LEFT_DOWN` = 25, `BUTTON_ID_LEFT_LEFT` = 26, `BUTTON_ID_LEFT_RIGHT` = 27, `BUTTON_ID_OK` = 28, `BUTTON_ID_CANCEL` = 29, `BUTTON_ID_MENU` = 30, `BUTTON_ID_BATTLE_ATTACK` = 31, `BUTTON_ID_BATTLE_MAGIC_ARTS` = 32, `BUTTON_ID_BATTLE_GUARD` = 33, `BUTTON_ID_BATTLE_MENU` = 34, `BUTTON_ID_BATTLE_SHIFT` = 35, `BUTTON_ID_BATTLE_FREE` = 36, `BUTTON_ID_BATTLE_APPEAL` = 37, `BUTTON_ID_BATTLE_TARGET` = 38, `BUTTON_ID_BATTLE_SWITCH` = 39 and 11 more

### Constants of CAMERA_FIX

`BTL_CAMERA_FIX_ABSOLUTE` = 0, `BTL_CAMERA_FIX_SYMMETRY_LINE` = 1, `BTL_CAMERA_FIX_SYMMETRY_POINT` = 2

### Constants of CANCEL_POINT

`BTL_UNIT_CP_ATTACK` = 0, `BTL_UNIT_CP_GUARD` = 1, `BTL_UNIT_CP_STEP` = 2, `BTL_UNIT_CP_MYSTIC` = 3

### Constants of CHARA

`CID_TOP` = 1, `CID_JUR` = 2, `CID_MIR` = 3, `CID_ALV` = 4, `CID_ELI` = 5, `CID_LOE` = 6, `CID_REI` = 7, `CID_GAI` = 8, `CID_MUS` = 9, `CID_TIP` = 10, `CID_NAH` = 11, `CID_JIL` = 12, `CID_WNG` = 13, `CID_AGU` = 14, `CID_PLZ` = 15, `CID_JAO` = 16, `CID_IVA` = 17, `CID_D01` = 18, `CID_MXW` = 19, `CID_EDE` = 20, `CID_CRA` = 21, `CID_DRO` = 22, `CID_HOU` = 23, `CID_FAT` = 24, `CID_MOT` = 25, `CID_WAR` = 26, `CID_SON` = 27, `CID_LET` = 28, `CID_D02` = 29, `CID_ISL` = 30, `CID_D03` = 31, `CID_YGS` = 32, `CID_D04` = 33, `CID_D05` = 34, `CID_D06` = 35, `CID_D07` = 36, `CID_IFU` = 37, `CID_SYL` = 38, `CID_WON` = 39, `CID_NOM` = 40 and 299 more

### Constants of CHARA_PARAM

`CPI_FORCE_IN_WATER` = 0, `CPI_FORCE_WATER_REFLECT` = 1, `CPI_FADEIN` = 2, `CPI_TERRAIN` = 3, `CPI_FOOTPRINT` = 4

### Constants of CHAT_LINK_DATA

`CHAT_LINK_LIST_DATA_PARAMETER_ID_NAME` = 0, `CHAT_LINK_LIST_DATA_PARAMETER_ID_CHAT_ID` = 1, `CHAT_LINK_LIST_DATA_PARAMETER_ID_KIND` = 2, `CHAT_LINK_LIST_DATA_PARAMETER_ID_IS_BOOT` = 3, `CHAT_LINK_LIST_DATA_PARAMETER_ID_IS_REGISTERED` = 4

### Constants of COMMAND_INPUT

`MENU_COMMAND_INPUT_CHECK_ALL` = -1

### Constants of CONDITION

`BTL_AS_CONDITION_KIND_NONE` = 0, `BTL_AS_CONDITION_KIND_DEAD` = 1, `BTL_AS_CONDITION_KIND_RELEASE_DEAD` = 2, `BTL_AS_CONDITION_KIND_POISON` = 3, `BTL_AS_CONDITION_KIND_SEAL_MA` = 4, `BTL_AS_CONDITION_KIND_SEAL_SKILL` = 5, `BTL_AS_CONDITION_KIND_STONE` = 6, `BTL_AS_CONDITION_KIND_RELEASE_POISON` = 7, `BTL_AS_CONDITION_KIND_RELEASE_SEAL` = 8, `BTL_AS_CONDITION_KIND_RELEASE_STONE` = 9, `BTL_AS_CONDITION_KIND_RELEASE_ABNORMAL` = 10, `BTL_AS_CONDITION_KIND_INC_PHYSICAL_OFFENSE` = 11, `BTL_AS_CONDITION_KIND_INC_PHYSICAL_DEFENSE` = 12, `BTL_AS_CONDITION_KIND_INC_MAGICAL_OFFENSE` = 13, `BTL_AS_CONDITION_KIND_INC_MAGICAL_DEFENSE` = 14, `BTL_AS_CONDITION_KIND_INC_MOVE_SPEED` = 15, `BTL_AS_CONDITION_KIND_DEC_PHYSICAL_OFFENSE` = 16, `BTL_AS_CONDITION_KIND_DEC_PHYSICAL_DEFENSE` = 17, `BTL_AS_CONDITION_KIND_DEC_MAGICAL_OFFENSE` = 18, `BTL_AS_CONDITION_KIND_DEC_MAGICAL_DEFENSE` = 19, `BTL_AS_CONDITION_KIND_RELEASE_CHANGE` = 20, `BTL_AS_CONDITION_KIND_FAINT` = 21, `BTL_AS_CONDITION_KIND_REVIVE` = 22, `BTL_AS_CONDITION_KIND_INVALIDATE_ABNORMAL` = 23, `BTL_AS_CONDITION_KIND_INVALIDATE_CHANGE` = 24, `BTL_AS_CONDITION_KIND_RECOVER_HP` = 25, `BTL_AS_CONDITION_KIND_RECOVER_TP` = 26, `BTL_AS_CONDITION_KIND_RELEASE_FAINT` = 27, `BTL_AS_CONDITION_KIND_DISABLE_LINK` = 28, `BTL_AS_CONDITION_KIND_RELEASE_DISABLE_LINK` = 29, `BTL_AS_CONDITION_KIND_MENTAL_POISON` = 30, `BTL_AS_CONDITION_KIND_RELEASE_MENTAL_POISON` = 31, `BTL_AS_CONDITION_KIND_FORCE_DEAD` = 32, `BTL_AS_CONDITION_KIND_ADD_ELEMENT_FIRE` = 33, `BTL_AS_CONDITION_KIND_ADD_ELEMENT_WATER` = 34, `BTL_AS_CONDITION_KIND_ADD_ELEMENT_WIND` = 35, `BTL_AS_CONDITION_KIND_ADD_ELEMENT_EARTH` = 36, `BTL_AS_CONDITION_KIND_ADD_ELEMENT_LIGHT` = 37, `BTL_AS_CONDITION_KIND_ADD_ELEMENT_DARK` = 38

### Constants of CONFIG

`CONFIG_PARAM_ID_MESSAGE_SPEED` = 0, `CONFIG_PARAM_ID_BATTLE_RANK` = 1, `CONFIG_PARAM_ID_BATTLE_DYNAMIC_CAMERA` = 2, `CONFIG_PARAM_ID_BATTLE_ENCOUNT_CAMERA` = 3, `CONFIG_PARAM_ID_BATTLE_ENCOUNT` = 4, `CONFIG_PARAM_ID_MAP_CAMERA_SPEED` = 5, `CONFIG_PARAM_ID_MAP_CAMERA_YAW` = 6, `CONFIG_PARAM_ID_MAP_CAMERA_PITCH` = 7, `CONFIG_PARAM_ID_MAP_CAMERA_AUTO_ADJUST` = 8, `CONFIG_PARAM_ID_SOUND_OUTPUT` = 9, `CONFIG_PARAM_ID_VOLUEME_ALL` = 10, `CONFIG_PARAM_ID_VOLUEME_BGM` = 11, `CONFIG_PARAM_ID_VOLUEME_SE` = 12, `CONFIG_PARAM_ID_VOLUEME_VOICE` = 13, `CONFIG_PARAM_ID_VOLUEME_MOVIE` = 14, `CONFIG_PARAM_ID_VIBRATION` = 15, `CONFIG_PARAM_ID_BRIGHTNESS` = 16, `CONFIG_PARAM_ID_AUTOMESSAGE` = 17, `CONFIG_PARAM_ID_EXTEND_INPUT_AHEAD` = 18, `CONFIG_PARAM_ID_NAVIGATION_MAP_ROTATE_FIXED` = 19, `CONFIG_PARAM_ID_CAPTION` = 20, `CONFIG_PARAM_ID_MAP_CAMERA_DISTANCE` = 21, `CONFIG_PARAM_ID_MINI_MAP` = 22, `CONFIG_PARAM_ID_LOCATION_MAP` = 23, `CONFIG_PARAM_ID_VOICEA_LANGUAGE` = 24, `CONFIG_PARAM_ID_EVENT_SKIP` = 25, `CONFIG_PARAM_ID_BTL_CAPTION` = 27, `CONFIG_PARAM_ID_BTL_BGM` = 28, `CONFIG_PARAM_ID_EVENT_POINT` = 29

### Constants of CONTROL_F

`BEGIN_MENU_CONTROL_COMMON_PARAM_F` = 0, `END_MENU_CONTROL_COMMON_PARAM_F` = 99, `BEGIN_MENU_CONTROL_CURSOR_PARAM_F` = 100, `END_MENU_CONTROL_CURSOR_PARAM_F` = 199, `BEGIN_MENU_CONTROL_LIST_PARAM_F` = 200, `MENU_CONTROL_LIST_PARAM_F_SCROLL_RATE_HORIZONTAL` = 201, `MENU_CONTROL_LIST_PARAM_F_SCROLL_RATE_VERTICAL` = 202, `MENU_CONTROL_LIST_PARAM_F_SCROLL_MOVE_RATIO_HORIZONTAL` = 203, `MENU_CONTROL_LIST_PARAM_F_SCROLL_MOVE_RATIO_VERTICAL` = 204, `END_MENU_CONTROL_LIST_PARAM_F` = 299, `BEGIN_MENU_CONTROL_STRING_PARAM_F` = 300, `MENU_CONTROL_STRING_PARAM_F_RENDER_WIDTH` = 301, `MENU_CONTROL_STRING_PARAM_F_RENDER_HEIGHT` = 302, `MENU_CONTROL_STRING_PARAM_F_FONT_WIDTH` = 303, `MENU_CONTROL_STRING_PARAM_F_FONT_HEIGHT` = 304, `MENU_CONTROL_STRING_PARAM_F_OUTLINE_PIXEL` = 305, `MENU_CONTROL_STRING_PARAM_F_DROP_SHADOW_OFFSET_X` = 306, `MENU_CONTROL_STRING_PARAM_F_DROP_SHADOW_OFFSET_Y` = 307, `MENU_CONTROL_STRING_PARAM_F_MIRROR_MULTIPLY` = 308, `MENU_CONTROL_STRING_PARAM_F_MIRROR_ALPHA` = 309, `MENU_CONTROL_STRING_PARAM_F_MIRROR_ADJUST_OFFSET` = 310, `MENU_CONTROL_STRING_PARAM_F_ITALIC_RADIAN` = 311, `END_MENU_CONTROL_STRING_PARAM_F` = 399, `BEGIN_MENU_CONTROL_GAUGE_PARAM_F` = 400, `MENU_CONTROL_GAUGE_PARAM_F_RATE` = 401, `MENU_CONTROL_GAUGE_PARAM_F_RATE_1` = 402, `MENU_CONTROL_GAUGE_PARAM_F_RATE_2` = 403, `MENU_CONTROL_GAUGE_PARAM_F_RATE_3` = 404, `END_MENU_CONTROL_GAUGE_PARAM_F` = 499, `BEGIN_MENU_CONTROL_SCROLL_BAR_PARAM_F` = 500, `MENU_CONTROL_SCROLL_BAR_PARAM_F_SCALE` = 501, `MENU_CONTROL_SCROLL_BAR_PARAM_F_MOVE_VALUE` = 502, `MENU_CONTROL_SCROLL_BAR_PARAM_F_SIZE_VALUE` = 503, `END_MENU_CONTROL_SCROLL_BAR_PARAM_F` = 599, `BEGIN_MENU_CONTROL_HEXAGON_PARAM_F` = 600, `END_MENU_CONTROL_HEXAGON_PARAM_F` = 699

### Constants of CONTROL_I

`BEGIN_MENU_CONTROL_COMMON_PARAM_I` = 0, `MENU_CONTROL_COMMON_PARAM_I_FOCUS` = 1, `MENU_CONTROL_COMMON_PARAM_I_ENABLE_FOCUS` = 2, `MENU_CONTROL_COMMON_PARAM_I_DIRTY_FLAG` = 3, `END_MENU_CONTROL_COMMON_PARAM_I` = 99, `BEGIN_MENU_CONTROL_CURSOR_PARAM_I` = 100, `MENU_CONTROL_CURSOR_PARAM_I_FREEING` = 101, `MENU_CONTROL_CURSOR_PARAM_I_MOVING` = 102, `END_MENU_CONTROL_CURSOR_PARAM_I` = 199, `BEGIN_MENU_CONTROL_LIST_PARAM_I` = 200, `MENU_CONTROL_LIST_PARAM_I_ELEMENT_SIZE` = 201, `MENU_CONTROL_LIST_PARAM_I_ITEM_COUNT` = 202, `MENU_CONTROL_LIST_PARAM_I_SELECT_INDEX` = 203, `MENU_CONTROL_LIST_PARAM_I_EDGE_STOP` = 204, `MENU_CONTROL_LIST_PARAM_I_LINE_LOOP` = 205, `MENU_CONTROL_LIST_PARAM_I_LAST_TO_TOP` = 206, `MENU_CONTROL_LIST_PARAM_I_CURSOR_INDEX` = 207, `MENU_CONTROL_LIST_PARAM_I_VIEW_LINE_HORIZONTAL` = 208, `MENU_CONTROL_LIST_PARAM_I_VIEW_LINE_VERTICAL` = 209, `MENU_CONTROL_LIST_PARAM_I_WORK_LINE` = 210, `MENU_CONTROL_LIST_PARAM_I_WORK_LINE_HORIZONTAL` = 211, `MENU_CONTROL_LIST_PARAM_I_WORK_LINE_VERTICAL` = 212, `MENU_CONTROL_LIST_PARAM_I_SCROLL_OFFSET_HORIZONTAL` = 213, `MENU_CONTROL_LIST_PARAM_I_SCROLL_OFFSET_VERTICAL` = 214, `MENU_CONTROL_LIST_PARAM_I_VIEW_BASE_INDEX_HORIZONTAL` = 215, `MENU_CONTROL_LIST_PARAM_I_VIEW_BASE_INDEX_VERTICAL` = 216, `MENU_CONTROL_LIST_PARAM_I_SELECT_INDEX_ADAPTER` = 217, `MENU_CONTROL_LIST_PARAM_I_VIEW_BASE_INDEX` = 218, `MENU_CONTROL_LIST_PARAM_I_ENABLE_ADAPTER` = 219, `MENU_CONTROL_LIST_PARAM_I_AUTO_UPDATE_ADAPTER` = 220, `MENU_CONTROL_LIST_PARAM_I_SELECT_INDEX_HORIZONTAL` = 221, `MENU_CONTROL_LIST_PARAM_I_SELECT_INDEX_VERTICAL` = 222, `MENU_CONTROL_LIST_PARAM_I_VIEW_END_INDEX` = 223, `MENU_CONTROL_LIST_PARAM_I_STRICT_DIRTY_CHECK` = 224, `END_MENU_CONTROL_LIST_PARAM_I` = 299, `BEGIN_MENU_CONTROL_STRING_PARAM_I` = 300, `MENU_CONTROL_STRING_PARAM_I_ANALYZE_SKIP_COLOR` = 301, `MENU_CONTROL_STRING_PARAM_I_ANALYZE_SKIP_RUBY` = 302, `MENU_CONTROL_STRING_PARAM_I_FONT_INDEX` = 303, `MENU_CONTROL_STRING_PARAM_I_LINE_ALIGNMENT` = 304 and 40 more

### Constants of CONTROL_S

`BEGIN_MENU_CONTROL_COMMON_PARAM_S` = 0, `MENU_CONTROL_COMMON_PARAM_S_DEBUG_NAME` = 1, `END_MENU_CONTROL_COMMON_PARAM_S` = 99, `BEGIN_MENU_CONTROL_CURSOR_PARAM_S` = 100, `END_MENU_CONTROL_CURSOR_PARAM_S` = 199, `BEGIN_MENU_CONTROL_LIST_PARAM_S` = 200, `END_MENU_CONTROL_LIST_PARAM_S` = 299, `BEGIN_MENU_CONTROL_STRING_PARAM_S` = 300, `MENU_CONTROL_STRING_PARAM_S_COLOR_ID` = 301, `MENU_CONTROL_STRING_PARAM_S_BODY_COLOR_ID` = 302, `MENU_CONTROL_STRING_PARAM_S_RUBY_COLOR_ID` = 303, `MENU_CONTROL_STRING_PARAM_S_OUTLINE_COLOR_ID` = 304, `MENU_CONTROL_STRING_PARAM_S_DROP_SHADOW_COLOR_ID` = 305, `MENU_CONTROL_STRING_PARAM_S_OVERRIDE_COLOR_ID` = 306, `MENU_CONTROL_STRING_PARAM_S_OVERRIDE_BODY_COLOR_ID` = 307, `MENU_CONTROL_STRING_PARAM_S_OVERRIDE_RUBY_COLOR_ID` = 308, `MENU_CONTROL_STRING_PARAM_S_OVERRIDE_OUTLINE_COLOR_ID` = 309, `MENU_CONTROL_STRING_PARAM_S_OVERRIDE_DROP_SHADOW_COLOR_ID` = 310, `END_MENU_CONTROL_STRING_PARAM_S` = 399, `BEGIN_MENU_CONTROL_GAUGE_PARAM_S` = 400, `MENU_CONTROL_GUAGE_PARAM_S_MOTION_NAME` = 401, `MENU_CONTROL_GUAGE_PARAM_S_MOTION_NAME_1` = 402, `MENU_CONTROL_GUAGE_PARAM_S_MOTION_NAME_2` = 403, `MENU_CONTROL_GUAGE_PARAM_S_MOTION_NAME_3` = 404, `END_MENU_CONTROL_GAUGE_PARAM_S` = 499, `BEGIN_MENU_CONTROL_SCROLL_BAR_PARAM_S` = 500, `END_MENU_CONTROL_SCROLL_BAR_PARAM_S` = 599, `BEGIN_MENU_CONTROL_HEXAGON_PARAM_S` = 600, `END_MENU_CONTROL_HEXAGON_PARAM_S` = 699

### Constants of CURSOR_MOVE

`MENU_FOCUS_CURSOR_MOVE_TYPE_NORMAL` = 0, `MENU_FOCUS_CURSOR_MOVE_TYPE_SLAVE` = 1, `MENU_FOCUS_CURSOR_MOVE_TYPE_FREE` = 2

### Constants of DISABLE_INPUT

`BTL_DISABLE_INPUT_MENU` = 0, `BTL_DISABLE_INPUT_SWITCH_OPERATION` = 1, `BTL_DISABLE_INPUT_SWITCH_UNIT` = 2, `BTL_DISABLE_INPUT_LINK` = 3, `BTL_DISABLE_INPUT_EXCHANGE_UNIT` = 4, `BTL_DISABLE_INPUT_SHORTCUT_INTERVENTION` = 5, `BTL_DISABLE_INPUT_ROTATE_UNIT` = 6, `BTL_DISABLE_INPUT_MOVE` = 7, `BTL_DISABLE_INPUT_TARGET` = 8, `BTL_DISABLE_INPUT_GUARD` = 9, `BTL_DISABLE_INPUT_STEP` = 10, `BTL_DISABLE_INPUT_ATTACK_NORMAL` = 11, `BTL_DISABLE_INPUT_ATTACK_MAGIC_ARTS` = 12, `BTL_DISABLE_INPUT_SHORTCUT` = 13, `BTL_DISABLE_INPUT_APPEAL` = 14

### Constants of EFFECT_GET

`eBTL_EFF_GET_PARAM_COMMON` = 0, `eBTL_EFF_GET_PARAM_POINTLIGHT_COLOR_R` = 1, `eBTL_EFF_GET_PARAM_POINTLIGHT_COLOR_G` = 2, `eBTL_EFF_GET_PARAM_POINTLIGHT_COLOR_B` = 3, `eBTL_EFF_GET_PARAM_CHILDREN_EXIST` = 4, `eBTL_EFF_GET_PARAM_ANIMATION_TIME` = 5, `eBTL_EFF_GET_PARAM_USER_MTX` = 512, `eBTL_EFF_GET_PARAM_MTX` = 513, `eBTL_EFF_GET_PARAM_BATTLE_ONLY` = 4096, `eBTL_EFF_GET_PARAM_IS_BOOT` = 4097, `eBTL_EFF_GET_PARAM_MAGICARTS_ID` = 4098, `eBTL_EFF_GET_PARAM_IS_MAGIC` = 4099, `eBTL_EFF_GET_PARAM_IS_END` = 4100

### Constants of EFFECT_LABEL

`EFF_BTM_006` = 0, `EFF_BTM_017` = 1, `EFF_BTM_024` = 2, `EFF_BTS_000` = 3, `EFF_BTS_130` = 4, `EFF_BTS_135` = 7, `EFF_BTS_136` = 8, `EFF_BTS_138` = 10, `EFF_BTS_134` = 11, `EFF_BTM_033` = 13, `EFF_BTM_034` = 14, `EFF_BTM_035` = 15, `EFF_BTS_139` = 16, `EFF_BTS_140` = 17, `EFF_BTS_141` = 18, `EFF_BTM_001` = 19, `EFF_BTS_142` = 20, `EFF_BTS_143` = 21, `EFF_BTM_030` = 22, `EFF_BTS_055` = 23, `EFF_BTS_058` = 24, `EFF_BTM_005` = 25, `EFF_BTS_056` = 26, `EFF_BTS_057` = 27, `EFF_BTS_059` = 28, `EFF_BTS_060` = 29, `EFF_BTM_009` = 30, `EFF_BTS_020` = 31, `EFF_BTS_021` = 32, `EFF_BTS_049` = 33, `EFF_BTM_016` = 34, `EFF_BTM_002` = 35, `EFF_BTM_014` = 36, `EFF_BTS_062` = 37, `EFF_BTM_010` = 38, `EFF_BTM_038` = 39, `EFF_BTS_120` = 40, `EFF_BTM_039` = 41, `EFF_BTM_040` = 42, `EFF_BTM_036` = 43 and 603 more

### Constants of EFFECT_PARAM

`eBTL_EFF_PARAM_AT_COL` = 0, `eBTL_EFF_PARAM_STENCIL` = 1, `eBTL_EFF_PARAM_CHANGE_SPECIAL` = 2, `eBTL_EFF_PARAM_LIFE` = 3, `eBTL_EFF_PARAM_AT_COL_ATK_STATUS` = 4, `eBTL_EFF_PARAM_AT_COL_ENABLE` = 5, `eBTL_EFF_PARAM_HIT_DELETE` = 6, `eBTL_EFF_PARAM_DELETE_TYPE` = 7, `eBTL_EFF_PARAM_DELETE_NONE_CALLSCRIPT_END` = 8, `eBTL_EFF_PARAM_EARTH` = 9, `eBTL_EFF_PARAM_AT_COL_SCALE` = 10, `eBTL_EFF_PARAM_EFFECT_GROUP_DEAD_IGNORE` = 11, `eBTL_EFF_PARAM_AT_COL_HISTORY_CLEAR` = 12, `eBTL_EFF_PARAM_AT_COL_LIMITED_TARGET` = 13, `eBTL_EFF_PARAM_REPLACE_AT_COL_HISTORY_EFFECT_GROUP` = 14, `eBTL_EFF_PARAM_ATTACH_OWNER_ALPHA` = 15, `eBTL_EFF_PARAM_AT_COL_KNOCK_BACK_DATUM` = 16, `eBTL_EFF_PARAM_HIT_DELETE_EARTH` = 17, `eBTL_EFF_PARAM_AT_COL_ATK_ID` = 18, `eBTL_EFF_PARAM_GROUND_CLIP` = 19, `eBTL_EFF_PARAM_DISABLE_AUTO_SET_COLOR_PATTERN` = 20, `eBTL_EFF_PARAM_BIAS_Z` = 21, `eBTL_EFF_PARAM_MANUAL_SET_GLOW_COLOR` = 22, `eBTL_EFF_PARAM_GADGET_DISCONNECT` = 256, `eBTL_EFF_PARAM_GADGET_PRIORITY_BEFORE` = 257, `eBTL_EFF_PARAM_GADGET_PRIORITY_AFTER` = 258, `eBTL_EFF_PARAM_GADGET_PRIORITY_INC` = 259, `eBTL_EFF_PARAM_GADGET_PRIORITY_DEC` = 260, `eBTL_EFF_PARAM_COLOR_PATTERN` = 261, `eBTL_EFF_PARAM_MOTION_SPEED` = 262, `eBTL_EFF_PARAM_POINTLIGHT_COLOR` = 263, `eBTL_EFF_PARAM_COLOR_PATTERN_FROM_ELEMENT` = 264, `eBTL_EFF_PARAM_GADGET_PRIORITY` = 265, `eBTL_EFF_PARAM_GADGET_PARTS_ANM_TIME` = 266, `eBTL_EFF_PARAM_USER_MTX` = 512, `eBTL_EFF_PARAM_USER_MTX_MULT_MOVE` = 513, `eBTL_EFF_PARAM_USER_MTX_MULT_DIR_MOVE` = 514, `eBTL_EFF_PARAM_USER_MTX_MULT_DIR_MOVE_XZ` = 515, `eBTL_EFF_PARAM_USER_MTX_MULT_ROT_X` = 516, `eBTL_EFF_PARAM_USER_MTX_MULT_ROT_Y` = 517 and 13 more

### Constants of ELEMENT

`BTL_ELEMENT_NONE` = 0, `BTL_ELEMENT_FIRE` = 1, `BTL_ELEMENT_WATER` = 2, `BTL_ELEMENT_WIND` = 3, `BTL_ELEMENT_EARTH` = 4, `BTL_ELEMENT_LIGHT` = 5, `BTL_ELEMENT_DARK` = 6, `BTL_ELEMENT_THUNDER` = 7, `BTL_ELEMENT_ICE` = 8, `BTL_ELEMENT_ORIGIN` = 9

### Constants of ENCOUNTER

`BTL_ENCOUNTER_TYPE_NORMAL` = 0, `BTL_ENCOUNTER_TYPE_BACK` = 1, `BTL_ENCOUNTER_TYPE_ADVANTAGE` = 2, `BTL_ENCOUNTER_TYPE_ADVANTAGE_PLUS` = 3

### Constants of ENEMY_GROUP

`BTL_EG_EVE_000` = 1, `BTL_EG_EVE_001` = 2, `BTL_EG_EVE_002` = 3, `BTL_EG_EVE_003` = 4, `BTL_EG_EVE_004` = 5, `BTL_EG_EVE_005` = 6, `BTL_EG_EVE_006` = 7, `BTL_EG_EVE_007` = 8, `BTL_EG_EVE_008` = 9, `BTL_EG_EVE_009` = 10, `BTL_EG_EVE_010` = 11, `BTL_EG_EVE_011` = 12, `BTL_EG_EVE_012` = 13, `BTL_EG_EVE_013` = 14, `BTL_EG_EVE_014` = 15, `BTL_EG_EVE_015` = 16, `BTL_EG_EVE_016` = 17, `BTL_EG_EVE_017` = 18, `BTL_EG_EVE_018` = 19, `BTL_EG_EVE_019` = 20, `BTL_EG_EVE_020` = 21, `BTL_EG_EVE_021` = 22, `BTL_EG_EVE_022` = 23, `BTL_EG_EVE_023` = 24, `BTL_EG_EVE_024` = 25, `BTL_EG_EVE_025` = 26, `BTL_EG_EVE_026` = 27, `BTL_EG_EVE_027` = 28, `BTL_EG_EVE_028` = 29, `BTL_EG_EVE_029` = 30, `BTL_EG_EVE_030` = 31, `BTL_EG_EVE_031` = 32, `BTL_EG_EVE_032` = 33, `BTL_EG_EVE_033` = 34, `BTL_EG_EVE_034` = 35, `BTL_EG_EVE_035` = 36, `BTL_EG_EVE_036` = 37, `BTL_EG_EVE_037` = 38, `BTL_EG_EVE_038` = 39, `BTL_EG_EVE_039` = 40 and 1175 more

### Constants of EVENT_LIST

`EVENT_LIST_MEP_JUR_000` = 0, `EVENT_LIST_MEP_JUR_001` = 1, `EVENT_LIST_MEP_JUR_002` = 2, `EVENT_LIST_MEP_JUR_003` = 3, `EVENT_LIST_MEP_JUR_004` = 4, `EVENT_LIST_MEP_JUR_005` = 5, `EVENT_LIST_MEP_JUR_006` = 6, `EVENT_LIST_MEP_JUR_007` = 7, `EVENT_LIST_MEP_JUR_008` = 8, `EVENT_LIST_MEP_JUR_009` = 9, `EVENT_LIST_MEP_JUR_010` = 10, `EVENT_LIST_MEP_JUR_011` = 11, `EVENT_LIST_MEP_JUR_012` = 12, `EVENT_LIST_MEP_JUR_013` = 13, `EVENT_LIST_MEP_JUR_014` = 14, `EVENT_LIST_MEP_JUR_015` = 15, `EVENT_LIST_MEP_JUR_016` = 16, `EVENT_LIST_MEP_JUR_017` = 17, `EVENT_LIST_MEP_JUR_018` = 18, `EVENT_LIST_MEP_JUR_019` = 19, `EVENT_LIST_MEP_JUR_020` = 20, `EVENT_LIST_MEP_JUR_021` = 21, `EVENT_LIST_MEP_JUR_022` = 22, `EVENT_LIST_MEP_JUR_023` = 23, `EVENT_LIST_MEP_JUR_024` = 24, `EVENT_LIST_MEP_JUR_025` = 25, `EVENT_LIST_MEP_JUR_026` = 26, `EVENT_LIST_MEP_JUR_027` = 27, `EVENT_LIST_MEP_JUR_028` = 28, `EVENT_LIST_MEP_JUR_029` = 29, `EVENT_LIST_MEP_JUR_030` = 30, `EVENT_LIST_MEP_JUR_031` = 31, `EVENT_LIST_MEP_JUR_032` = 32, `EVENT_LIST_MEP_JUR_033` = 33, `EVENT_LIST_MEP_JUR_034` = 34, `EVENT_LIST_MEP_JUR_035` = 35, `EVENT_LIST_MEP_JUR_036` = 36, `EVENT_LIST_MEP_JUR_037` = 37, `EVENT_LIST_MEP_JUR_038` = 38, `EVENT_LIST_MEP_JUR_039` = 39 and 179 more

### Constants of EVENT_LIST_DATA

`EVENT_LIST_DATA_PARAMETER_ID_TITLE` = 0, `EVENT_LIST_DATA_PARAMETER_ID_CATEGORY` = 1, `EVENT_LIST_DATA_PARAMETER_ID_ROUTE` = 2, `EVENT_LIST_DATA_PARAMETER_ID_IS_EVENT_WAY` = 3, `EVENT_LIST_DATA_PARAMETER_ID_IS_EVENT_COMPLETE` = 4, `EVENT_LIST_DATA_PARAMETER_ID_IS_EVENT_FAILED` = 5, `EVENT_LIST_DATA_PARAMETER_ID_IS_PURPOSE_WAY` = 6, `EVENT_LIST_DATA_PARAMETER_ID_IS_PURPOSE_COMPLETE` = 7, `EVENT_LIST_DATA_PARAMETER_ID_IS_PURPOSE_FAILED` = 8, `EVENT_LIST_DATA_PARAMETER_ID_TOTAL_PURPOSE_NUM` = 9, `EVENT_LIST_DATA_PARAMETER_ID_COMPLETE_PURPOSE_NUM` = 10, `EVENT_LIST_DATA_PARAMETER_ID_PURPOSE` = 11, `EVENT_LIST_DATA_PARAMETER_ID_SYNOPSIS` = 12

### Constants of FAME

`FAME_NONE` = 0, `FAME_MONSTER_1` = 1, `FAME_MONSTER_2` = 2, `FAME_MONSTER_3` = 3, `FAME_MONSTER_4` = 4, `FAME_MONSTER_5` = 5, `FAME_ITEM_1` = 6, `FAME_ITEM_2` = 7, `FAME_ITEM_3` = 8, `FAME_ITEM_4` = 9, `FAME_ITEM_5` = 10, `FAME_SUB_EVE_1` = 11, `FAME_SUB_EVE_2` = 12, `FAME_SUB_EVE_3` = 13, `FAME_SUB_EVE_4` = 14, `FAME_SUB_EVE_5` = 15, `FAME_LONG_CHAT_1` = 16, `FAME_LONG_CHAT_2` = 17, `FAME_LONG_CHAT_3` = 18, `FAME_LONG_CHAT_4` = 19, `FAME_LONG_CHAT_5` = 20, `FAME_TRESURE_1` = 21, `FAME_TRESURE_2` = 22, `FAME_TRESURE_3` = 23, `FAME_TRESURE_4` = 24, `FAME_TRESURE_5` = 25, `FAME_RAND_TRESURE_1` = 26, `FAME_RAND_TRESURE_2` = 27, `FAME_RAND_TRESURE_3` = 28, `FAME_RAND_TRESURE_4` = 29, `FAME_RAND_TRESURE_5` = 30, `FAME_EX_TRESURE_1` = 31, `FAME_EX_TRESURE_2` = 32, `FAME_EX_TRESURE_3` = 33, `FAME_EX_TRESURE_4` = 34, `FAME_EX_TRESURE_5` = 35, `FAME_BLACK_FEATHER_1` = 36, `FAME_BLACK_FEATHER_2` = 37, `FAME_BLACK_FEATHER_3` = 38, `FAME_BLACK_FEATHER_4` = 39 and 188 more

### Constants of FAME_DATA

`FAME_DATA_PARAMETER_ID_NAME` = 0, `FAME_DATA_PARAMETER_ID_EXPLAIN` = 1, `FAME_DATA_PARAMETER_ID_GRADE` = 2, `FAME_DATA_PARAMETER_ID_TROPHY` = 3, `FAME_DATA_PARAMETER_ID_GET` = 4, `FAME_DATA_PARAMETER_ID_SECRET` = 5, `FAME_DATA_PARAMETER_ID_VALUE` = 6, `FAME_DATA_PARAMETER_ID_PROGRESS_VALUE` = 7, `FAME_DATA_PARAMETER_ID_RECORD_LINK` = 8

### Constants of FAME_REQUEST

`FAME_GET_REQUEST_FLAG_DEFAULT` = 0, `FAME_GET_REQUEST_FLAG_QUICK` = 1

### Constants of FCHAT_FLAG

`BTL_FC_FLAG_GEN` = 10, `BTL_FC_FLAG_LINK_ON_01_JUR` = 11, `BTL_FC_FLAG_LINK_ON_01_MIR` = 12, `BTL_FC_FLAG_LINK_ON_01_ALV` = 13, `BTL_FC_FLAG_LINK_ON_01_ELI` = 14, `BTL_FC_FLAG_LINK_ON_01_LOE` = 15, `BTL_FC_FLAG_LINK_ON_01_REI` = 16, `BTL_FC_FLAG_LINK_ON_01_TIP` = 17, `BTL_FC_FLAG_LINK_ON_02_JUR` = 18, `BTL_FC_FLAG_LINK_ON_02_MIR` = 19, `BTL_FC_FLAG_LINK_ON_02_ALV` = 20, `BTL_FC_FLAG_LINK_ON_02_ELI` = 21, `BTL_FC_FLAG_LINK_ON_02_LOE` = 22, `BTL_FC_FLAG_LINK_ON_02_REI` = 23, `BTL_FC_FLAG_LINK_ON_02_TIP` = 24, `BTL_FC_FLAG_LINK_ON_01_GAI` = 25, `BTL_FC_FLAG_LINK_ON_01_MUS` = 26, `BTL_FC_FLAG_LINK_ON_01_JIL` = 27, `BTL_FC_FLAG_LINK_ON_01_SER` = 28, `BTL_FC_FLAG_LINK_ON_01_WNG` = 29, `BTL_FC_FLAG_LINK_ON_01_PLZ` = 30, `BTL_FC_FLAG_LINK_ON_01_AGU` = 31, `BTL_FC_FLAG_LINK_ON_01_JAO` = 32, `BTL_FC_FLAG_LINK_ORIGINAL_01_JUR` = 33, `BTL_FC_FLAG_LINK_ORIGINAL_01_MIR` = 34, `BTL_FC_FLAG_LINK_ORIGINAL_01_ALV` = 35, `BTL_FC_FLAG_LINK_ORIGINAL_01_ELI` = 36, `BTL_FC_FLAG_LINK_ORIGINAL_01_LOE` = 37, `BTL_FC_FLAG_LINK_ORIGINAL_01_REI` = 38, `BTL_FC_FLAG_LINK_ORIGINAL_01_TIP` = 39, `BTL_FC_FLAG_LINK_ORIGINAL_02_JUR` = 40, `BTL_FC_FLAG_LINK_ORIGINAL_02_MIR` = 41, `BTL_FC_FLAG_LINK_ORIGINAL_02_ALV` = 42, `BTL_FC_FLAG_LINK_ORIGINAL_02_ELI` = 43, `BTL_FC_FLAG_LINK_ORIGINAL_02_LOE` = 44, `BTL_FC_FLAG_LINK_ORIGINAL_02_REI` = 45, `BTL_FC_FLAG_LINK_ORIGINAL_02_TIP` = 46, `BTL_FC_FLAG_LINK_FAINT_JUR` = 47, `BTL_FC_FLAG_LINK_FAINT_MIR` = 48, `BTL_FC_FLAG_LINK_FAINT_ALV` = 49 and 148 more

### Constants of FIXED_STATUS

`PLAYER_FIXED_STATUS_NONE` = 0, `PLAYER_FIXED_STATUS_MIN_LEVEL` = 1, `PLAYER_FIXED_STATUS_MAX_LEVEL` = 2, `PLAYER_FIXED_STATUS_MIN_EXP` = 3, `PLAYER_FIXED_STATUS_MAX_EXP` = 4, `PLAYER_FIXED_STATUS_MIN_HP` = 5, `PLAYER_FIXED_STATUS_MAX_HP` = 6, `PLAYER_FIXED_STATUS_MAX_ENEMY_HP` = 7, `PLAYER_FIXED_STATUS_MIN_TP` = 8, `PLAYER_FIXED_STATUS_MAX_TP` = 9, `PLAYER_FIXED_STATUS_MAX_ENEMY_TP` = 10, `PLAYER_FIXED_STATUS_MIN_AC` = 11, `PLAYER_FIXED_STATUS_MAX_AC` = 12, `PLAYER_FIXED_STATUS_MIN_SP` = 13, `PLAYER_FIXED_STATUS_MAX_SP` = 14, `PLAYER_FIXED_STATUS_MIN_GP` = 15, `PLAYER_FIXED_STATUS_MAX_GP` = 16, `PLAYER_FIXED_STATUS_MIN_PARAMETER` = 17, `PLAYER_FIXED_STATUS_MAX_PARAMETER` = 18, `PLAYER_FIXED_STATUS_MIN_LUCK` = 19, `PLAYER_FIXED_STATUS_MAX_LUCK` = 20, `PLAYER_FIXED_STATUS_MIN_ELEMENT_ENDURANCE` = 21, `PLAYER_FIXED_STATUS_MAX_ELEMENT_ENDURANCE` = 22, `PLAYER_FIXED_STATUS_MIN_ELEMENT_DAMAGE_RATE` = 23, `PLAYER_FIXED_STATUS_MAX_ELEMENT_DAMAGE_RATE` = 24, `PLAYER_FIXED_STATUS_MIN_MAGIC_ARTS_COUNTER` = 25, `PLAYER_FIXED_STATUS_MAX_MAGIC_ARTS_COUNTER` = 26, `PLAYER_FIXED_STATUS_MIN_COUNTER` = 27, `PLAYER_FIXED_STATUS_MAX_COUNTER` = 28, `PLAYER_FIXED_STATUS_MAX_OVER_LIMITS` = 29, `PLAYER_FIXED_STATUS_OVER_LIMITS_CONTINUE_TIME` = 30, `PLAYER_FIXED_STATUS_OVER_LIMITS_DECREMENT_TIME` = 31, `PLAYER_FIXED_STATUS_MIN_LINK_FRAME` = 32, `PLAYER_FIXED_STATUS_MAX_LINK_FRAME` = 33, `PLAYER_FIXED_STATUS_MIN_LINK_HISTORY` = 34, `PLAYER_FIXED_STATUS_MAX_LINK_HISTORY` = 35, `PLAYER_FIXED_STATUS_DYING_HP_RATE` = 36, `PLAYER_FIXED_STATUS_EXTRA_AC_COUNT` = 37, `PLAYER_FIXED_STATUS_MIN_FORMATION_INDEX_X` = 38, `PLAYER_FIXED_STATUS_MAX_FORMATION_INDEX_X` = 39 and 2 more

### Constants of GADGET_FLAG

`GADGET_FLAG_SHADOW` = 1, `GADGET_FLAG_PAUSE` = 2, `GADGET_FLAG_VIEW_RADIUS` = 4, `GADGET_FLAG_HIDE` = 8, `GADGET_FLAG_ADD_ABONE` = 16, `GADGET_FLAG_NO_PARTS_ANIMATION` = 32, `GADGET_FLAG_IK` = 64, `GADGET_FLAG_ONESHOT` = 128, `GADGET_FLAG_SKY` = 256, `GADGET_FLAG_LIGHTAREA` = 512, `GADGET_FLAG_PRIVATE_WIND` = 1024, `GADGET_FLAG_CHECK_SPHERE` = 2048, `GADGET_FLAG_MAP` = 4096, `GADGET_FLAG_SCRIPT_EXTEND` = 8192, `GADGET_FLAG_NO_LOOKAT_BODY` = 16384, `GADGET_FLAG_BLINK` = 32768, `GADGET_FLAG_TALK` = 65536, `GADGET_FLAG_RUN_SCRIPT_ALWAYS` = 131072, `GADGET_FLAG_GLOW` = 262144, `GADGET_FLAG_NO_GLOBAL_SPEED` = 524288, `GADGET_FLAG_NEGAPOSI` = 1048576, `GADGET_FLAG_GRAYSCALE` = 2097152, `GADGET_FLAG_ORIGINAL` = 4194304

### Constants of GAMESTATE

`GAMESTATE_NONE` = 0, `GAMESTATE_GAME` = 1, `GAMESTATE_BATTLE` = 2, `GAMESTATE_MENU` = 3, `GAMESTATE_MOVIE` = 4, `GAMESTATE_DEBUGVIEWER` = 5, `GAMESTATE_DEBUGINFO` = 6, `GAMESTATE_DEBUGSKIP` = 7, `GAMESTATE_DEBUG` = 8, `GAMESTATE_PAUSE` = 9, `GAMESTATE_CHANGEMAP` = 10, `GAMESTATE_DEMO` = 11, `GAMESTATE_MAPACTION` = 12, `GAMESTATE_CONVERSATION` = 13, `GAMESTATE_TRACTION` = 14, `GAMESTATE_LOGO` = 15, `GAMESTATE_TITLE` = 16, `GAMESTATE_CHAT` = 17, `GAMESTATE_MINIGAME` = 18, `GAMESTATE_SOFTWARERESET` = 19, `GAMESTATE_EVENTSKIP` = 20, `GAMESTATE_EVENT` = 21, `GAMESTATE_SEARCH` = 22, `GAMESTATE_PUBLICITY` = 23, `GAMESTATE_FINALIZE` = 24, `GAMESTATE_LOCATIONMAP` = 25, `GAMESTATE_BATTLE_MENU` = 26, `GAMESTATE_SHORTCHAT` = 27, `GAMESTATE_BATTLE_TARGET` = 28, `GAMESTATE_INITIALIZE` = 29, `GAMESTATE_TREASURE` = 30, `GAMESTATE_ENCOUNT` = 31, `GAMESTATE_CREDIT` = 32, `GAMESTATE_BATTLE_RESULT` = 33, `GAMESTATE_INIT_DLC` = 34, `GAMESTATE_SETUP` = 35, `GAMESTATE_CLEARSAVE` = 36, `GAMESTATE_DEBUG_SCENE` = 37, `GAMESTATE_DEBUG_TASKSTOP` = 38, `GAMESTATE_OPERATION_POSSIBLE` = 39 and 5 more

### Constants of GRADE_SHOP

`GRADE_SHOP_NONE` = 0, `GRADE_SHOP_TRANSFER_HALF_GP` = 1, `GRADE_SHOP_TRANSFER_ALL_GP` = 2, `GRADE_SHOP_TRANSFER_SHOP_LEVEL` = 3, `GRADE_SHOP_MAX_ITEM_30` = 4, `GRADE_SHOP_MAX_ITEM_99` = 5, `GRADE_SHOP_TRANSFER_GALD` = 6, `GRADE_SHOP_TRANSFER_ITEM_TOOL` = 7, `GRADE_SHOP_TRANSFER_ITEM_MATERIAL` = 8, `GRADE_SHOP_TRANSFER_ITEM_VISUAL` = 9, `GRADE_SHOP_TRANSFER_ITEM_ACCESSORY` = 10, `GRADE_SHOP_GET_SPECIAL_ITEM` = 11, `GRADE_SHOP_TRANSFER_ITEM_SPECIAL_WEAPON` = 12, `GRADE_SHOP_GET_EXP_MULTIPLY_2` = 13, `GRADE_SHOP_GET_EXP_MULTIPLY_5` = 14, `GRADE_SHOP_GET_GALD_MULTIPLY_2` = 15, `GRADE_SHOP_ITEM_DROP_MULTIPLY_2` = 16, `GRADE_SHOP_SHOP_BUILD_POINT_MULTIPLY_2` = 17, `GRADE_SHOP_ALL_CHAT_OPEN` = 18, `GRADE_SHOP_OVL_GAUGE_MULTIPLY_2` = 19, `GRADE_SHOP_AC_MAX_PLUS_1` = 20, `GRADE_SHOP_AC_MAX_PLUS_2` = 21, `GRADE_SHOP_RANSFER_MAGIC_ARTS_COUNT` = 22, `GRADE_SHOP_SKILL_SP_1` = 23, `GRADE_SHOP_CRITICAL_PER_MULTIPLY_5` = 24, `GRADE_SHOP_DAMAGE_MULTIPLY_2` = 25, `GRADE_SHOP_MAGIC_ARTS_TP_COST_DOWN` = 26, `GRADE_SHOP_TRANSFER_SKILL_ITEM` = 27, `GRADE_SHOP_SHOP_ITEM_50_OFF` = 28

### Constants of GRADE_SHOP_DATA

`GRADE_SHOP_DATA_PARAMETER_ID_NAME` = 0, `GRADE_SHOP_DATA_PARAMETER_ID_EXPLAIN` = 1, `GRADE_SHOP_DATA_PARAMETER_ID_PRICE` = 2

### Constants of GROUP_SET

`eBTL_EFF_GROUP_SET_PARAM_SET` = 4096, `eBTL_EFF_GROUP_SET_PARAM_DELETE` = 4097, `eBTL_EFF_GROUP_SET_PARAM_BOOT` = 4098, `eBTL_EFF_GROUP_SET_PARAM_REGISTER_EFFECT` = 4099, `eBTL_EFF_GROUP_SET_PARAM_ADD_COMMAND` = 4100, `eBTL_EFF_GROUP_SET_PARAM_DELETE_NONE_CALLSCRIPT_END` = 4101, `eBTL_EFF_GROUP_SET_PARAM_CALC` = 4352

### Constants of GROWTH_ARROW

`MENU_GROWTH_MODEL_ARROW_COMMAND_INVALID` = 0, `MENU_GROWTH_MODEL_ARROW_ADD_INSTANCE_FROM_PERMISSION_LIST` = 1, `MENU_GROWTH_MODEL_ARROW_ADD_INSTANCE_FROM_NEAR_ESSENTIAL_SKILL_NODE` = 2, `MENU_GROWTH_MODEL_ARROW_CLEAR_INSTANCE` = 3, `MENU_GROWTH_MODEL_ARROW_FADE_IN` = 4, `MENU_GROWTH_MODEL_ARROW_FADE_OUT` = 5, `MENU_GROWTH_MODEL_ARROW_SET_OFFSET` = 6

### Constants of GROWTH_F

`MENU_GROWTH_PARAM_F_NONE` = 0, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_STRENGTH` = 1, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_STAMINA` = 2, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_AGILITY` = 3, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_DEXTERITY` = 4, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_SPIRIT` = 5, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_INTELLIGENCE` = 6, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_HP` = 7, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_TP` = 8, `MENU_GROWTH_PARAM_F_AUTO_NAVIGATION_SP` = 9, `MENU_GROWTH_PARAM_F_GLOBAL_CAMERA_ZOOM_SPEED` = 10, `MENU_GROWTH_PARAM_F_GLOBAL_CAMERA_ZOOM_MINIMUM_FRAME` = 11, `MENU_GROWTH_PARAM_F_GLOBAL_CAMERA_ZOOM_MAXIMUM_FRAME` = 12, `MENU_GROWTH_PARAM_F_GLOBAL_MOVE_CURSOR_SPEED` = 13, `MENU_GROWTH_PARAM_F_GLOBAL_MOVE_CURSOR_MINIMUM_FRAME` = 14, `MENU_GROWTH_PARAM_F_GLOBAL_MOVE_CURSOR_MAXIMUM_FRAME` = 15, `MENU_GROWTH_PARAM_F_GLOBAL_CHANGE_PROFILE_FADE_FRAME` = 16, `MENU_GROWTH_PARAM_F_GLOBAL_CHANGE_PROFILE_BLANK_FRAME` = 17, `MENU_GROWTH_PARAM_F_GLOBAL_GROW_UP_MODEL_FADE_FRAME` = 18, `MENU_GROWTH_PARAM_F_GLOBAL_GROW_UP_MODEL_FADE_MAX_ALPHA` = 19, `MENU_GROWTH_PARAM_F_GLOBAL_WARP_CURSOR_SPEED` = 20, `MENU_GROWTH_PARAM_F_GLOBAL_WARP_CURSOR_MINIMUM_FRAME` = 21, `MENU_GROWTH_PARAM_F_GLOBAL_WARP_CURSOR_MAXIMUM_FRAME` = 22

### Constants of GROWTH_FIXED_I

`PLAYER_STATUS_GROWTH_FIXED_PARAMETER_INVALID` = 0, `PLAYER_STATUS_GROWTH_FIXED_PARAMETER_DEFAULT_ORB_LEVEL` = 1, `PLAYER_STATUS_GROWTH_FIXED_PARAMETER_MAX_ORB_LEVEL` = 2, `PLAYER_STATUS_GROWTH_FIXED_MIN_GROWABLE_LEVEL` = 3, `PLAYER_STATUS_GROWTH_FIXED_MAX_GROWABLE_LEVEL` = 4

### Constants of GROWTH_I

`MENU_GROWTH_PARAM_I_NONE` = 0, `MENU_GROWTH_PARAM_I_RUNNING_AUTO_NAVIGATION` = 1, `MENU_GROWTH_PARAM_I_AUTO_NAVIGATION_LEARNING_TECHNIQUE` = 2, `MENU_GROWTH_PARAM_I_ENABLE_MOVE_CURSOR` = 3, `MENU_GROWTH_PARAM_I_ENABLE_CAMERA_ZOOM` = 4, `MENU_GROWTH_PARAM_I_ENABLE_NODE_PERMISSION` = 5, `MENU_GROWTH_PARAM_I_CURRENT_PARTY_ID` = 6, `MENU_GROWTH_PARAM_I_CURRENT_ORB_SHEET` = 7, `MENU_GROWTH_PARAM_I_CURRENT_NODE_ID` = 8, `MENU_GROWTH_PARAM_I_AUTO_NAVIGATION_GP` = 9

### Constants of GROWTH_LEARN

`GROWTH_LEARN_DATA_PARAMATER_ID_SKILL_ID` = 0, `GROWTH_LEARN_DATA_PARAMATER_ID_MAGICARTS_ID` = 1

### Constants of GROWTH_NODE_I

`GROWTH_MODEL_DATA_LIST_NODE_I_INDEX` = 0, `GROWTH_MODEL_DATA_LIST_NODE_I_TYPE` = 1, `GROWTH_MODEL_DATA_LIST_NODE_I_TYPE_IN_ID` = 2, `GROWTH_MODEL_DATA_LIST_NODE_I_DEPTH_TYPE` = 3, `GROWTH_MODEL_DATA_LIST_NODE_I_DEPTH_IN_ID` = 4

### Constants of GROWTH_ORB_I

`PLAYER_STATUS_GROWTH_ORB_PARAM_I_LEVEL` = 0, `PLAYER_STATUS_GROWTH_ORB_PARAM_I_NUM_ENABLE_NODE` = 1, `PLAYER_STATUS_GROWTH_ORB_PARAM_I_NUM_ENABLE_LINE` = 2, `PLAYER_STATUS_GROWTH_ORB_PARAM_I_NUM_ENABLE_PLANE` = 3, `PLAYER_STATUS_GROWTH_ORB_PARAM_I_CURRENT_NODE` = 4, `PLAYER_STATUS_GROWTH_ORB_PARAM_I_IS_GROWTH` = 5

### Constants of GROWTH_RELEASE

`PLAYER_STATUS_GROWTH_FLAG_NODE` = 0, `PLAYER_STATUS_GROWTH_FLAG_LINE` = 1, `PLAYER_STATUS_GROWTH_FLAG_PLANE` = 2

### Constants of GROWTH_SKILL_NODE_I

`GROWTH_MODEL_DATA_LIST_SKILL_NODE_I_INDEX` = 0, `GROWTH_MODEL_DATA_LIST_SKILL_NODE_I_TYPE` = 1, `GROWTH_MODEL_DATA_LIST_SKILL_NODE_I_TYPE_IN_ID` = 2, `GROWTH_MODEL_DATA_LIST_SKILL_NODE_I_DEPTH_TYPE` = 3, `GROWTH_MODEL_DATA_LIST_SKILL_NODE_I_DEPTH_IN_ID` = 4, `GROWTH_MODEL_DATA_LIST_SKILL_NODE_I_PLANE_ID` = 5

### Constants of GROWTH_VARIABLE_I

`PLAYER_STATUS_GROWTH_VAR_PARAM_I_INVALID` = 0, `PLAYER_STATUS_GROWTH_VAR_PARAM_I_NUM_ORB_SHEET` = 1, `PLAYER_STATUS_GROWTH_VAR_PARAM_I_NUM_ENABLE_MAX_ORB_SHEET` = 2

### Constants of INFORMATION_ICON

`BTL_IF_INFORMATION_ICON_TYPE_NONE` = 0, `BTL_IF_INFORMATION_ICON_TYPE_ARTS` = 1, `BTL_IF_INFORMATION_ICON_TYPE_SPECIAL` = 2, `BTL_IF_INFORMATION_ICON_TYPE_ARTS_COMBINATION` = 3, `BTL_IF_INFORMATION_ICON_TYPE_MAGIC_LOW` = 4, `BTL_IF_INFORMATION_ICON_TYPE_MAGIC_MIDDLE` = 5, `BTL_IF_INFORMATION_ICON_TYPE_MAGIC_HIGH` = 6, `BTL_IF_INFORMATION_ICON_TYPE_MAGIC_SPECIAL` = 7, `BTL_IF_INFORMATION_ICON_TYPE_MYSTIC` = 8, `BTL_IF_INFORMATION_ICON_TYPE_SUPPORT` = 9, `BTL_IF_INFORMATION_ICON_TYPE_ITEM_GUMI` = 10, `BTL_IF_INFORMATION_ICON_TYPE_ITEM_BOTTLE` = 11, `BTL_IF_INFORMATION_ICON_TYPE_ITEM_SUPPORT` = 12

### Constants of INFORMATION_KIND

`BTL_IF_INFORMATION_KIND_MAGICARTS` = 0, `BTL_IF_INFORMATION_KIND_SYSTEM` = 1

### Constants of ITEM

`ITEM_NO_APPLE_GUMMI` = 1, `ITEM_NO_LEMON_GUMMI` = 2, `ITEM_NO_ORANGE_GUMMI` = 3, `ITEM_NO_PINE_GUMMI` = 4, `ITEM_NO_MIX_GUMMI` = 5, `ITEM_NO_MIRACLE_GUMMI` = 6, `ITEM_NO_TREAT` = 7, `ITEM_NO_STRONG_TREET` = 8, `ITEM_NO_SPECIFIC` = 9, `ITEM_NO_SPECIFIC_PLUS` = 10, `ITEM_NO_ELIXIR` = 11, `ITEM_NO_OMEGA_ELIXIR` = 12, `ITEM_NO_LIFE_BOTTLE` = 13, `ITEM_NO_LINK_BOTTLE` = 14, `ITEM_NO_POISON_BOTTLE` = 15, `ITEM_NO_SEAL_BOTTLE` = 16, `ITEM_NO_STONE_BOTTLE` = 17, `ITEM_NO_DENY_BOTTLE` = 18, `ITEM_NO_PANACEA_BOTTLE` = 19, `ITEM_NO_LIQUEUR_BOTTLE` = 20, `ITEM_NO_COCKTAIL_BOTTLE` = 21, `ITEM_NO_HOLY_BOTTLE` = 22, `ITEM_NO_DARK_BOTTLE` = 23, `ITEM_NO_ICE_CANDY` = 24, `ITEM_NO_ATARI_STICK` = 25, `ITEM_NO_HAZURE_STICK` = 26, `ITEM_NO_ALLDIVIDE` = 27, `ITEM_NO_HOUR_GLASS` = 28, `ITEM_NO_SAGE` = 29, `ITEM_NO_SAVORY` = 30, `ITEM_NO_ROSEMARY` = 31, `ITEM_NO_LAVENDER` = 32, `ITEM_NO_VERVAIN` = 33, `ITEM_NO_CHAMOMILE` = 34, `ITEM_NO_BASIL` = 35, `ITEM_NO_SAFFRON` = 36, `ITEM_NO_JASMINE` = 37, `ITEM_NO_BLUE_SAGE` = 38, `ITEM_NO_BLUE_SAVORY` = 39, `ITEM_NO_BLUE_ROSEMARY` = 40 and 725 more

### Constants of ITEM_DATA

`ITEM_DATA_PARAMATER_ID_NAME` = 0, `ITEM_DATA_PARAMATER_ID_PRICE` = 1, `ITEM_DATA_PARAMATER_ID_SELL_RATE` = 2, `ITEM_DATA_PARAMATER_ID_KIND` = 3, `ITEM_DATA_PARAMATER_ID_FLAG` = 4, `ITEM_DATA_PARAMATER_ID_EXPLANATION` = 5, `ITEM_DATA_PARAMATER_ID_TOOL_DATA` = 6, `ITEM_DATA_PARAMATER_ID_CHARA_DEF` = 7, `ITEM_DATA_PARAMATER_ID_ELEMENT_ATTACK` = 8, `ITEM_DATA_PARAMATER_ID_ELEMENT_DEFENCE` = 9, `ITEM_DATA_PARAMATER_ID_ATTACK` = 10, `ITEM_DATA_PARAMATER_ID_MAGIC` = 11, `ITEM_DATA_PARAMATER_ID_DEFENCE` = 12, `ITEM_DATA_PARAMATER_ID_MAGIC_DEFENCE` = 13, `ITEM_DATA_PARAMATER_ID_EFFECT_LABEL` = 14, `ITEM_DATA_PARAMATER_ID_EQUIP_CHARACTER` = 15, `ITEM_DATA_PARAMATER_ID_TOOL_CONDITION` = 16, `ITEM_DATA_PARAMATER_ID_TOOL_TARGET` = 17, `ITEM_DATA_PARAMATER_ID_BUY_LEVEL` = 18, `ITEM_DATA_PARAMATER_ID_PRICE_CUT_LEVEL` = 19, `ITEM_DATA_PARAMATER_ID_PRICE_CUT_RATE` = 20, `ITEM_DATA_PARAMATER_ID_ICON_FILE` = 21, `ITEM_DATA_PARAMATER_ID_SHOP_POINT` = 22, `ITEM_DATA_PARAMATER_ID_LABEL` = 23, `ITEM_DATA_PARAMATER_ID_GET_FLAG` = 24, `ITEM_DATA_PARAMATER_ID_MAX_NUM` = 25, `ITEM_DATA_PARAMATER_ID_MIN_SCALE` = 26, `ITEM_DATA_PARAMATER_ID_MAX_SCALE` = 27, `ITEM_DATA_PARAMATER_ID_VALID` = 28, `ITEM_DATA_PARAMATER_ID_COOK_BATTLE_NUM` = 29, `ITEM_DATA_PARAMATER_ID_VERSION` = 30, `ITEM_DATA_PARAMATER_ID_IS_GUMMI` = 31, `ITEM_DATA_PARAMATER_ID_KIND_ICON_TAG` = 32, `ITEM_DATA_PARAMATER_ID_AGILITY` = 33

### Constants of KIND

`BTL_UNIT_KIND_PC` = 0, `BTL_UNIT_KIND_ENEMY` = 1, `BTL_UNIT_KIND_OBJECT` = 2

### Constants of LIST_MOVE

`CONTROL_LIST_MOVE_REQUEST_UP` = 0, `CONTROL_LIST_MOVE_REQUEST_DOWN` = 1, `CONTROL_LIST_MOVE_REQUEST_LEFT` = 2, `CONTROL_LIST_MOVE_REQUEST_RIGHT` = 3, `CONTROL_LIST_MOVE_REQUEST_PAGE_UP` = 4, `CONTROL_LIST_MOVE_REQUEST_PAGE_DOWN` = 5

### Constants of MAKER_F

`BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_F` = 0, `END_MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_F` = 99, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_BASIC_PARAM_F` = 100, `MENU_WIDGET_PRIMITIVE_MAKER_BASIC_PARAM_F_WIDTH` = 101, `MENU_WIDGET_PRIMITIVE_MAKER_BASIC_PARAM_F_HEIGHT` = 102, `END_MENU_WIDGET_PRIMITIVE_MAKER_BASIC_PARAM_F` = 199, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_QUADRATIC_PARAM_F` = 200, `END_MENU_WIDGET_PRIMITIVE_MAKER_QUADRATIC_PARAM_F` = 299, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F` = 300, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_POINT_X` = 301, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_POINT_Y` = 302, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_POINT_Z` = 303, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_POINT_X` = 304, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_POINT_Y` = 305, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_POINT_Z` = 306, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_CONTROL_POINT_X` = 307, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_CONTROL_POINT_Y` = 308, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_CONTROL_POINT_Z` = 309, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_WIDTH` = 310, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_WIDTH_RATE` = 311, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_WIDTH_RATE` = 312, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_COLOR_R` = 313, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_COLOR_G` = 314, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_COLOR_B` = 315, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_START_COLOR_A` = 316, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_COLOR_R` = 317, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_COLOR_G` = 318, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_COLOR_B` = 319, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_END_COLOR_A` = 320, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_REPEAT_INTERVAL_X` = 321, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_REPEAT_INTERVAL_Y` = 322, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_TEXTURE_OFFSET_X` = 323, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F_TEXTURE_OFFSET_Y` = 324, `END_MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_F` = 399, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_F` = 400, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_F_CIRCLE_COLOR_X_R` = 401, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_F_CIRCLE_COLOR_X_G` = 402, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_F_CIRCLE_COLOR_X_B` = 403, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_F_CIRCLE_COLOR_X_A` = 404, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_F_CIRCLE_COLOR_Y_R` = 405 and 40 more

### Constants of MAKER_I

`BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I` = 0, `MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I_VERTEX_FORMAT` = 1, `MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I_PRIMITIVE_TYPE` = 2, `MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I_NUM_VERTEX` = 3, `MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I_NUM_INDEX` = 4, `MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I_VERTEX_BUFFER_SIZE` = 5, `MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I_INDEX_BUFFER_SIZE` = 6, `END_MENU_WIDGET_PRIMITIVE_MAKER_COMMON_PARAM_I` = 99, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_BASIC_PARAM_I` = 100, `END_MENU_WIDGET_PRIMITIVE_MAKER_BASIC_PARAM_I` = 199, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_QUADRATIC_PARAM_I` = 200, `END_MENU_WIDGET_PRIMITIVE_MAKER_QUADRATIC_PARAM_I` = 299, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_I` = 300, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_I_PLOT` = 301, `MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_I_REPEAT_ENABLE` = 302, `END_MENU_WIDGET_PRIMITIVE_MAKER_B_SPLINE_PARAM_I` = 399, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_I` = 400, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_I_CIRCLE_DIVISION_X` = 401, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_I_CIRCLE_DIVISION_Y` = 402, `MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_I_CIRCLE_DIVISION_Z` = 403, `END_MENU_WIDGET_PRIMITIVE_MAKER_SPHERE_PARAM_I` = 499, `BEGIN_MENU_WIDGET_PRIMITIVE_MAKER_AXIS_PARAM_I` = 500, `MENU_WIDGET_PRIMITIVE_MAKER_AXIS_PARAM_I_ARROW_DIVISION` = 501, `END_MENU_WIDGET_PRIMITIVE_MAKER_AXIS_PARAM_I` = 599

### Constants of MENU_ARTS

`MENU_MAGIC_ARTS_DATA_PARAMATER_ID_NAME` = 0, `MENU_MAGIC_ARTS_DATA_PARAMATER_ID_EXPLANATION` = 1, `MENU_MAGIC_ARTS_DATA_PARAMATER_ID_KIND` = 2, `MENU_MAGIC_ARTS_DATA_PARAMATER_ID_ELEMENT` = 3, `MENU_MAGIC_ARTS_DATA_PARAMATER_ID_TP` = 4, `MENU_MAGIC_ARTS_DATA_PARAMATER_ID_IS_USE_STATE_BATTLE` = 5, `MENU_MAGIC_ARTS_DATA_PARAMATER_ID_SUB_PARAMETER` = 6, `MENU_MAGIC_ARTS_DATA_PARAMATER_ID_IS_COMBINATION_ABLE` = 7, `MAX_MENU_MAGIC_ARTS_DATA_PARAMATER_ID` = 8

### Constants of MENU_BLEND

`MENU_WIDGET_PRIMITIVE_BLEND_SET_NONE` = 0, `MENU_WIDGET_PRIMITIVE_BLEND_SET_ALPHA_TEST` = 1, `MENU_WIDGET_PRIMITIVE_BLEND_SET_NORMAL` = 2, `MENU_WIDGET_PRIMITIVE_BLEND_SET_ADD` = 3, `MENU_WIDGET_PRIMITIVE_BLEND_SET_SUBTRACT` = 4, `MENU_WIDGET_PRIMITIVE_BLEND_SET_ALPHA_MASK_ADD` = 5, `MENU_WIDGET_PRIMITIVE_BLEND_SET_MULTIPLY` = 6, `MENU_WIDGET_PRIMITIVE_BLEND_SET_MULTIPLY_X2` = 7, `MENU_WIDGET_PRIMITIVE_BLEND_SET_SCREEN` = 8, `MENU_WIDGET_PRIMITIVE_BLEND_SET_REVERSE_SUBTRACT` = 9, `MENU_WIDGET_PRIMITIVE_BLEND_SET_OVER_MULTIPLY` = 10, `MENU_WIDGET_PRIMITIVE_BLEND_SET_INVERSE_MULTIPLY` = 11, `MENU_WIDGET_PRIMITIVE_BLEND_SET_PRE_MULTIPLIED_NORMAL` = 12, `MENU_WIDGET_PRIMITIVE_BLEND_SET_PRE_MULTIPLIED_ADD` = 13, `MENU_WIDGET_PRIMITIVE_BLEND_SET_PRE_MULTIPLIED_SUBTRACT` = 14, `MENU_WIDGET_PRIMITIVE_BLEND_SET_ALPHA_COVERAGE` = 15

### Constants of MENU_CAMERA

`MENU_CAMERA_F_FROM_X` = 0, `MENU_CAMERA_F_FROM_Y` = 1, `MENU_CAMERA_F_FROM_Z` = 2, `MENU_CAMERA_F_AT_X` = 3, `MENU_CAMERA_F_AT_Y` = 4, `MENU_CAMERA_F_AT_Z` = 5, `MENU_CAMERA_F_UP_X` = 6, `MENU_CAMERA_F_UP_Y` = 7, `MENU_CAMERA_F_UP_Z` = 8, `MENU_CAMERA_F_NEAR` = 9, `MENU_CAMERA_F_FAR` = 10, `MENU_CAMERA_F_FOV` = 11

### Constants of MENU_CONTROL

`MENU_CONTROL_TYPE_NONE` = 0, `MENU_CONTROL_TYPE_CURSOR` = 1, `MENU_CONTROL_TYPE_LIST` = 2, `MENU_CONTROL_TYPE_STRING` = 3, `MENU_CONTROL_TYPE_GAUGE` = 4, `MENU_CONTROL_TYPE_SCROLL_BAR` = 5, `MENU_CONTROL_TYPE_HEXAGON` = 6

### Constants of MENU_DATABASE

`MENU_BATTLE_DATABASE_ID_UNIT_STATUS` = 0, `MENU_BATTLE_DATABASE_ID_MAGIC_ARTS` = 1, `MENU_BATTLE_DATABASE_ID_UNIT_ABILITY` = 2, `MENU_BATTLE_DATABASE_ID_STRATEGY` = 3, `MAX_MENU_BATTLE_DATABASE_ID` = 4

### Constants of MENU_ENV

`MENU_ENV_HISTORY_SIZE` = 0, `MENU_ENV_ACTIVE_EVENT_INPUT` = 1, `MENU_ENV_PAUSE_CURRENT_ENGINE` = 2, `MENU_ENV_CURRENT_ENGINE_STATE` = 3, `MENU_ENV_VIEW_BACKGROUND` = 4, `MENU_ENV_VIEW_FOREGROUND` = 5, `MENU_ENV_CURRENT_FOCUS_HISTORY` = 6, `MENU_ENV_CURRENT_ENGINE_LOADING_FILE_ASYNC_TASK` = 7, `MENU_ENV_CURRENT_ENGINE_FILE_ASYNC_TASK_SIZE` = 8, `MENU_ENV_BACKGROUND_SHADER_TYPE` = 9, `MENU_ENV_BACKGROUND_ENABLE_OVER_1` = 10, `MENU_ENV_BACKGROUND_ENABLE_OVER_2` = 11, `MENU_ENV_INSTANCE_CURSOR_WIDGET_ID` = 12, `MENU_ENV_ACTIVE_GAMEPAD_INDEX` = 13, `MENU_ENV_MAIN_FRAMERATE` = 14, `MENU_ENV_RENDER_FRAMERATE` = 15, `MENU_ENV_GLOW_ENABLE` = 16, `MENU_ENV_CURRENT_ENGINE_SYSTEM_BUSY` = 17

### Constants of MENU_ENV_COLOR

`MENU_ENV_PC_BACKGROUND_COLOR` = 0, `MENU_ENV_PC_BACKGROUND_OVER_COLOR_1` = 1, `MENU_ENV_PC_BACKGROUND_OVER_COLOR_2` = 2

### Constants of MENU_ENV_F

`MENU_ENV_F_DEFAULT_OPEN_FRAME` = 0, `MENU_ENV_F_DEFAULT_CLOSE_FRAME` = 1, `MENU_ENV_F_DEFAULT_FADE_IN_FRAME` = 2, `MENU_ENV_F_DEFAULT_FADE_OUT_FRAME` = 3, `MENU_ENV_F_DEFAULT_FOCUS_CHANGE_FRAME` = 4, `MENU_ENV_F_DEFAULT_FOCUS_KILL_FRAME` = 5, `MENU_ENV_F_DEFAULT_CURSOR_MOVE_FRAME` = 6

### Constants of MENU_ENV_S

`MENU_ENV_S_MOTION_DEFAULT` = 0, `MENU_ENV_S_MOTION_OPEN` = 1, `MENU_ENV_S_MOTION_CLOSE` = 2, `MENU_ENV_S_CURRENT_ENGINE_CAMERA_NAME` = 3, `MENU_ENV_S_LASTEST_CLOSE_MENU_ID` = 4

### Constants of MENU_FOCUS_I

`MENU_FOCUS_PARAMETER_I_CURSOR_TYPE` = 0, `MENU_FOCUS_PARAMETER_I_CHANGING` = 1

### Constants of MENU_GADGET_I

`MENU_GADGET_PARAM_I_HIDE` = 0

### Constants of MENU_RENDER_PASS

`MENU_WIDGET_PRIMITIVE_RENDER_PASS_TYPE_DEFAULT` = 0, `MENU_WIDGET_PRIMITIVE_RENDER_PASS_TYPE_2D` = 1, `MENU_WIDGET_PRIMITIVE_RENDER_PASS_TYPE_BACKGROUND_2D` = 2, `MENU_WIDGET_PRIMITIVE_RENDER_PASS_TYPE_EFFECT` = 3, `MENU_WIDGET_PRIMITIVE_RENDER_PASS_TYPE_PRE` = 4

### Constants of MENU_SHADER

`MENU_WIDGET_PRIMITIVE_SHADER_TYPE_NORMAL` = 0, `MENU_WIDGET_PRIMITIVE_SHADER_TYPE_NO_TEXTURE` = 1, `MENU_WIDGET_PRIMITIVE_SHADER_TYPE_SEPARATE_COLOR_ALPHA` = 2, `MENU_WIDGET_PRIMITIVE_SHADER_TYPE_FONT` = 3, `MENU_WIDGET_PRIMITIVE_SHADER_TYPE_FONT_SKIP_VERTEX_COLOR` = 4, `MENU_WIDGET_PRIMITIVE_SHADER_TYPE_GRAY_SCALE` = 5, `MENU_WIDGET_PRIMITIVE_SHADER_TYPE_MOVIE` = 6

### Constants of MENU_STRATEGY

`MENU_STRATEGY_DATA_PARAMATER_ID_NAME` = 0, `MENU_STRATEGY_DATA_PARAMATER_ID_EXPLANATION` = 1, `MENU_STRATEGY_DATA_PARAMATER_ID_PARTY_ID_BIT` = 2, `MENU_STRATEGY_DATA_PARAMATER_ID_KIND` = 3, `MAX_MENU_STRATEGY_DATA_PARAMATER_ID` = 4

### Constants of MENU_UNIT

`MENU_UNIT_STATUS_DATA_PARAMATER_ID_NAME` = 0, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_EXPLANATION` = 1, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_ATTACH` = 2, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_PLACE` = 3, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_SCALE_MINI` = 4, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_HEIGHT_MINI` = 5, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_SCALE_BIG` = 6, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_HEIGHT_BIG` = 7, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_ICON` = 8, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_MODEL` = 9, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_MOTION` = 10, `MENU_UNIT_STATUS_DATA_PARAMATER_DROP0` = 11, `MENU_UNIT_STATUS_DATA_PARAMATER_DROP1` = 12, `MENU_UNIT_STATUS_DATA_PARAMATER_STEAL0` = 13, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_LEVEL` = 14, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_MAX_HP` = 15, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_MAX_TP` = 16, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_HP` = 17, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_TP` = 18, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_PHYSICAL_OFFENSE` = 19, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_PHYSICAL_DEFENSE` = 20, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_MAGICAL_OFFENSE` = 21, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_MAGICAL_DEFENSE` = 22, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_STRENGTH` = 23, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_STAMINA` = 24, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_INTELLIGENCE` = 25, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_SPIRIT` = 26, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_AGILITY` = 27, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_DEXTERITY` = 28, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_TYPE` = 29, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_EXP` = 30, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_GALD` = 31, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_FIRE` = 32, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_WATER` = 33, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_WIND` = 34, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_EARTH` = 35, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_LIGHT` = 36, `MENU_UNIT_STATUS_DATA_PARAMATER_ID_DARK` = 37, `MAX_MENU_UNIT_STATUS_DATA_PARAMATER_ID` = 38

### Constants of MESSAGE_WINDOW_FLAG

`MWF_DEFAULT` = 0, `MWF_NO_INPUT_CLOSE` = 1, `MWF_NO_CANCEL` = 2, `MWF_NO_PFONT` = 4, `MWF_ALIGN_CENTER` = 16, `MWF_ALIGN_RIGHT` = 32, `MWF_ALIGN_MIDDLE` = 64, `MWF_ALIGN_BOTTOM` = 128, `MWF_NO_DRAW_ICON` = 256, `MWF_NO_DRAW_WINDOW` = 512, `MWF_NO_DRAW_CAPTION` = 1024, `MWF_NO_LIP_SYNC` = 2048, `MWF_AUTO_RUN` = 4096, `MWF_SET_MESSAGE_SPEED` = 8192, `MWF_SET_MESSAGE_FONT_SIZE` = 16384, `MWF_NO_STOP_VOICE` = 32768, `MWF_PUT_ICON_MESSAGE_END` = 65536, `MWF_PUT_ICON_RIGHT_BOTTOM` = 131072, `MWF_NO_DRAW_MESSAGE` = 262144

### Constants of MESSAGE_WINDOW_PRIORITY

`MESSAGE_WINDOW_RENDER_PRIORITY_DEFAULT` = 0, `MESSAGE_WINDOW_RENDER_PRIORITY_HIGH` = 1

### Constants of MOTION

`BTL_UNIT_MOTION_INVALID` = -1, `BTL_UNIT_MOTION_STAY` = 0, `BTL_UNIT_MOTION_WALK` = 1, `BTL_UNIT_MOTION_MOVE_FORWARD` = 2, `BTL_UNIT_MOTION_MOVE_BACKWARD` = 3, `BTL_UNIT_MOTION_BRAKE` = 4, `BTL_UNIT_MOTION_GUARD` = 5, `BTL_UNIT_MOTION_STEP_FORWARD` = 6, `BTL_UNIT_MOTION_GUARD_MAGIC` = 7, `BTL_UNIT_MOTION_GUARD_BREAK` = 8, `BTL_UNIT_MOTION_JUMP_UPWARD` = 9, `BTL_UNIT_MOTION_JUMP_DOWNWARD` = 10, `BTL_UNIT_MOTION_LAND` = 11, `BTL_UNIT_MOTION_RECOVER` = 12, `BTL_UNIT_MOTION_STEP_BACKWARD` = 13, `BTL_UNIT_MOTION_ITEM` = 14, `BTL_UNIT_MOTION_DAMAGE_A` = 15, `BTL_UNIT_MOTION_DAMAGE_B` = 16, `BTL_UNIT_MOTION_BLOW_UPWARD` = 17, `BTL_UNIT_MOTION_BLOW_DOWNWARD` = 18, `BTL_UNIT_MOTION_BLOW_GROUND` = 19, `BTL_UNIT_MOTION_DOWN_UPWARD` = 20, `BTL_UNIT_MOTION_DOWN_DOWNWARD` = 21, `BTL_UNIT_MOTION_RISE_UPWARD` = 22, `BTL_UNIT_MOTION_RISE_DOWNWARD` = 23, `BTL_UNIT_MOTION_MAGIC_CHANT` = 24, `BTL_UNIT_MOTION_MAGIC_RELEASE` = 25, `BTL_UNIT_MOTION_FAINT` = 26, `BTL_UNIT_MOTION_APPEAL` = 27, `BTL_UNIT_MOTION_STAND` = 28, `BTL_UNIT_MOTION_GUARD_STIFF` = 29, `BTL_UNIT_MOTION_GUARD_MAGIC_STIFF` = 30, `BTL_UNIT_MOTION_DEAD` = 31, `BTL_UNIT_MOTION_MAGIC_END` = 32, `BTL_UNIT_MOTION_CHARGE` = 33, `BTL_UNIT_MOTION_AIR_STEP_FORWARD` = 34, `BTL_UNIT_MOTION_AIR_STEP_BACKWARD` = 35, `BTL_UNIT_MOTION_TOUCH_DOWN` = 36, `BTL_UNIT_MOTION_MAGIC_CHARGE` = 37, `BTL_UNIT_MOTION_SP_MAGIC_CHANT` = 400 and 2 more

### Constants of MOTION_CHANNEL

`MOTION_CHANNEL_BASE` = 0, `MOTION_CHANNEL_BASE1` = 1, `MOTION_CHANNEL_BASE2` = 2, `MOTION_CHANNEL_EYE` = 3, `MOTION_CHANNEL_MOUTH` = 4, `MOTION_CHANNEL_BLINK` = 5, `MOTION_CHANNEL_TALK` = 6, `MOTION_CHANNEL_EYE1` = 7, `MOTION_CHANNEL_EYEBALL` = 8, `MOTION_CHANNEL_EYEBROW` = 9, `MOTION_CHANNEL_CHEEK` = 10, `MOTION_CHANNEL_WATERY` = 11, `MOTION_CHANNEL_TEARS` = 12, `MOTION_CHANNEL_WOUND` = 13, `MOTION_CHANNEL_SWEAT` = 14, `MOTION_CHANNEL_TONGUE` = 15, `MOTION_CHANNEL_EYESTRAIN` = 16, `MOTION_CHANNEL_FACIAL_APPEND_END` = 17

### Constants of NPC_LOOK

`MAP_NPCLOOK_NONE` = 0, `MAP_NPCLOOK_DIRECTION` = 1, `MAP_NPCLOOK_RESUME` = 2, `MAP_NPCLOOK_LOOKAT` = 3

### Constants of PARAM

`BUPI_CATEGORY_CONDITION` = 0, `BUPI_ID` = 1, `BUPI_CTRL_NO` = 2, `BUPI_SLOT` = 3, `BUPI_KIND` = 4, `BUPI_GROUP` = 5, `BUPI_TYPE` = 6, `BUPI_OPERATION` = 7, `BUPI_STATE` = 8, `BUPI_STATE_PREV` = 9, `BUPI_STATE_TIME` = 10, `BUPI_EARTH` = 11, `BUPI_TARGET` = 12, `BUPI_TARGET_DIR` = 13, `BUPI_TARGET_DIST` = 14, `BUPI_TARGET_SQ_DIST` = 15, `BUPI_TARGET_PARTY` = 16, `BUPI_TARGET_PARTY_DIR` = 17, `BUPI_TARGET_PARTY_DIST` = 18, `BUPI_TARGET_PARTY_SQ_DIST` = 19, `BUPI_MAGIC_ARTS` = 20, `BUPI_REQUEST_MAGIC_ARTS` = 21, `BUPI_COMBINATION_HISTORY` = 22, `BUPI_COMPLETE_EFFECT_LOAD` = 23, `BUPI_COMPLETE_MAGIC_LOAD` = 24, `BUPI_LIVE` = 25, `BUPI_BIND` = 26, `BUPI_EVENT` = 27, `BUPI_PUPPET` = 28, `BUPI_PUPPET_MAGIC_END` = 29, `BUPI_LINK` = 30, `BUPI_LINK_PARTNER` = 31, `BUPI_LINK_FRAME` = 32, `BUPI_RADIUS` = 33, `BUPI_HEIGHT` = 34, `BUPI_WAIT_ATTACK_SHIFT` = 35, `BUPI_MAGIC_SHIFT_ARTS` = 36, `BUPI_ZOOM` = 37, `BUPI_HIDE` = 38, `BUPI_SYSTEM_MA` = 39 and 211 more

### Constants of PARTY_PARAM

`PARTY_PARAMATER_ID_GALD` = 0, `PARTY_PARAMETER_ID_GRADE` = 1, `PARTY_PARAMETER_ID_NUM_STANDARD` = 2, `PARTY_PARAMETER_ID_NUM_GUEST` = 3, `PARTY_PARAMETER_ID_MAX_GALD` = 4, `PARTY_PARAMETER_ID_MAX_GRADE` = 5, `PARTY_PARAMETER_ID_CURRENT_EVENT_LIST_NO` = 6, `PARTY_PARAMETER_ID_HOLY_BOTTLE` = 7, `PARTY_PARAMETER_ID_DARK_BOTTLE` = 8, `PARTY_PARAMETER_ID_IS_EFFECTIVE_COOK` = 9, `PARTY_PARAMETER_ID_ACTIVE_COOK` = 10, `PARTY_PARAMETER_ID_REMAIN_COOK_BATTLE_COUNT` = 11, `PARTY_PARAMETER_ID_TOTAL_GP` = 12, `PARTY_PARAMETER_ID_TOTAL_GP_WITHOUT_GUEST` = 13, `PARTY_PARAMETER_ID_TOTAL_GP_IN_PARTY` = 14, `PARTY_PARAMETER_ID_TOTAL_GP_IN_PARTY_WITHOUT_GUEST` = 15, `PARTY_PARAMETER_ID_GAME_CLEAR_COUNT` = 16, `PARTY_PARAMETER_ID_GAME_CLEAR_COUNT_JUR` = 17, `PARTY_PARAMETER_ID_GAME_CLEAR_COUNT_MIR` = 18, `PARTY_PARAMETER_ID_BEFORE_COOK` = 19, `PARTY_PARAMETER_ID_ENCOUNT` = 20, `PARTY_PARAMETER_ID_TACTICS_CHANGE_COUNT` = 21, `PARTY_PARAMETER_ID_TOTAL_WORLDMAP_JUMP_COUNT` = 22, `PARTY_PARAMETER_ID_DETAIL_WORLDMAP_JUMP_COUNT` = 23, `PARTY_PARAMETER_ID_GROWTHABLE_MEMBER` = 24, `PARTY_PARAMETER_ID_GROWTHABLE_MENBER_IN_PARTY` = 25, `PARTY_PARAMETER_ID_TOTAL_BLACK_FEATHER_COUNT` = 26

### Constants of PERMISSION_LIST

`MENU_GROWTH_PERMISSION_LIST_MAKER_INVALID` = 0, `MENU_GROWTH_PERMISSION_LIST_MAKER_DEPTH_1_H_NODE` = 1, `MENU_GROWTH_PERMISSION_LIST_MAKER_CURRENT_NODE_H_LINE` = 2, `MENU_GROWTH_PERMISSION_LIST_MAKER_CURRENT_NODE_IN_PLANE` = 3, `MENU_GROWTH_PERMISSION_LIST_MAKER_LINE_MAKE_NODES_IN_PLANE` = 4, `MENU_GROWTH_PERMISSION_LIST_MAKER_NODE_CONNECT_IN_LINE` = 5, `MENU_GROWTH_PERMISSION_LIST_MAKER_LINE_MAKE_NODES_IN_PLANES` = 6, `MENU_GROWTH_PERMISSION_LIST_MAKER_LINES_MAKE_NODES_IN_PLANES` = 7

### Constants of PLAYER_CONDITION

`PLAYER_CONDITION_ID_INC_PHYSICAL_OFFENSE` = 0, `PLAYER_CONDITION_ID_INC_PHYSICAL_DEFENSE` = 1, `PLAYER_CONDITION_ID_INC_MAGICAL_OFFENSE` = 2, `PLAYER_CONDITION_ID_INC_MAGICAL_DEFENSE` = 3, `PLAYER_CONDITION_ID_INC_MOVE_SPEED` = 4, `PLAYER_CONDITION_ID_DEC_PHYSICAL_OFFENSE` = 5, `PLAYER_CONDITION_ID_DEC_PHYSICAL_DEFENSE` = 6, `PLAYER_CONDITION_ID_DEC_MAGICAL_OFFENSE` = 7, `PLAYER_CONDITION_ID_DEC_MAGICAL_DEFENSE` = 8, `PLAYER_CONDITION_ID_BURN` = 9, `PLAYER_CONDITION_ID_WEAK` = 10, `PLAYER_CONDITION_ID_PARALYSIS` = 11, `PLAYER_CONDITION_ID_SLOW` = 12, `PLAYER_CONDITION_ID_CHARM` = 13, `PLAYER_CONDITION_ID_FEAR` = 14, `PLAYER_CONDITION_ID_FAINT` = 15, `PLAYER_CONDITION_ID_POISON` = 16, `PLAYER_CONDITION_ID_SEAL_MA` = 17, `PLAYER_CONDITION_ID_SEAL_SKILL` = 18, `PLAYER_CONDITION_ID_STONE` = 19, `PLAYER_CONDITION_ID_DEAD` = 20, `PLAYER_CONDITION_ID_REVIVE` = 21, `PLAYER_CONDITION_ID_INVALIDATE_ABNORMAL` = 22, `PLAYER_CONDITION_ID_INVALIDATE_CHANGE` = 23, `PLAYER_CONDITION_ID_DISABLE_LINK` = 24, `PLAYER_CONDITION_ID_MENTAL_POISON` = 25

### Constants of PLAYER_STATUS

`PLAYER_STATUS_ID_INVALID` = -1, `PLAYER_STATUS_ID_HP` = 0, `PLAYER_STATUS_ID_TP` = 1, `PLAYER_STATUS_ID_AC` = 2, `PLAYER_STATUS_ID_MAX_HP` = 3, `PLAYER_STATUS_ID_MAX_TP` = 4, `PLAYER_STATUS_ID_MAX_AC` = 5, `PLAYER_STATUS_ID_EXP` = 6, `PLAYER_STATUS_ID_LEVEL` = 7, `PLAYER_STATUS_ID_TYPE` = 8, `PLAYER_STATUS_ID_HP_RATE` = 9, `PLAYER_STATUS_ID_TP_RATE` = 10, `PLAYER_STATUS_ID_EXP_RATE` = 11, `PLAYER_STATUS_ID_FIRST_NAME` = 12, `PLAYER_STATUS_ID_LAST_NAME` = 13, `PLAYER_STATUS_ID_FULL_NAME` = 14, `PLAYER_STATUS_ID_PARTY_STANDARD` = 15, `PLAYER_STATUS_ID_PARTY_GUEST` = 16, `PLAYER_STATUS_ID_STRENGTH` = 17, `PLAYER_STATUS_ID_INTELLIGENCE` = 18, `PLAYER_STATUS_ID_STAMINA` = 19, `PLAYER_STATUS_ID_DEXTERITY` = 20, `PLAYER_STATUS_ID_AGILITY` = 21, `PLAYER_STATUS_ID_SPIRIT` = 22, `PLAYER_STATUS_ID_LUCK` = 23, `PLAYER_STATUS_ID_PHYSICAL_OFFENSE` = 24, `PLAYER_STATUS_ID_PHYSICAL_DEFENSE` = 25, `PLAYER_STATUS_ID_MAGICAL_OFFENSE` = 26, `PLAYER_STATUS_ID_MAGICAL_DEFENSE` = 27, `PLAYER_STATUS_ID_HP_STATE` = 28, `PLAYER_STATUS_ID_NEXT_EXP` = 29, `PLAYER_STATUS_ID_TOTAL_EXP` = 30, `PLAYER_STATUS_ID_EQUIPMENT_WEAPON` = 31, `PLAYER_STATUS_ID_EQUIPMENT_ARMOR` = 32, `PLAYER_STATUS_ID_EQUIPMENT_HELMET` = 33, `PLAYER_STATUS_ID_EQUIPMENT_ACCESSORY` = 34, `PLAYER_STATUS_ID_ATTACHMENT_COSTUME` = 35, `PLAYER_STATUS_ID_ATTACHMENT_HAIR` = 36, `PLAYER_STATUS_ID_ATTACHMENT_MAIN` = 37, `PLAYER_STATUS_ID_ATTACHMENT_SUB1` = 38 and 90 more

### Constants of PLAY_RECORD

`PLAY_RECORD_NONE` = 0, `PLAY_RECORD_PLAY_TIME` = 1, `PLAY_RECORD_FIND_ENEMY` = 2, `PLAY_RECORD_COLLECT_ITEM` = 3, `PLAY_RECORD_COMPLETE_SUB_EVENT` = 4, `PLAY_RECORD_COMPLETE_LONG_CHAT` = 5, `PLAY_RECORD_OPEN_TRESURE_BOX` = 6, `PLAY_RECORD_FIND_RANDOM_TRESURE` = 7, `PLAY_RECORD_FIND_AIFURIDO` = 8, `PLAY_RECORD_ENCOUNT_NUM` = 9, `PLAY_RECORD_SPECIAL_ENCOUNT_NUM` = 10, `PLAY_RECORD_MAX_HIT` = 11, `PLAY_RECORD_WEAK_ATTACK_NUM` = 12, `PLAY_RECORD_COMBINATION_MAGICARTS_USE_NUM` = 13, `PLAY_RECORD_COMBINATION_MAGICARTS_CHAIN_NUM` = 14, `PLAY_RECORD_USE_AUTO_ITEM_NUM` = 15, `PLAY_RECORD_EFFECT_COOK` = 16, `PLAY_RECORD_JUR_USE_SPECIFIC_SKILL_NUM` = 17, `PLAY_RECORD_MIR_USE_SPECIFIC_SKILL_NUM` = 18, `PLAY_RECORD_ALV_USE_SPECIFIC_SKILL_NUM` = 19, `PLAY_RECORD_ELI_USE_SPECIFIC_SKILL_NUM` = 20, `PLAY_RECORD_LOE_USE_SPECIFIC_SKILL_NUM` = 21, `PLAY_RECORD_REI_USE_SPECIFIC_SKILL_NUM` = 22, `PLAY_RECORD_JUR_USE_SUPPORT_SKILL_NUM` = 23, `PLAY_RECORD_MIR_USE_SUPPORT_SKILL_NUM` = 24, `PLAY_RECORD_ALV_USE_SUPPORT_SKILL_NUM` = 25, `PLAY_RECORD_ELI_USE_SUPPORT_SKILL_NUM` = 26, `PLAY_RECORD_LOE_USE_SUPPORT_SKILL_NUM` = 27, `PLAY_RECORD_REI_USE_SUPPORT_SKILL_NUM` = 28, `PLAY_RECORD_JUR_JOIN_BATTLE_RATE` = 29, `PLAY_RECORD_MIR_JOIN_BATTLE_RATE` = 30, `PLAY_RECORD_ALV_JOIN_BATTLE_RATE` = 31, `PLAY_RECORD_ELI_JOIN_BATTLE_RATE` = 32, `PLAY_RECORD_LOE_JOIN_BATTLE_RATE` = 33, `PLAY_RECORD_REI_JOIN_BATTLE_RATE` = 34, `PLAY_RECORD_JUR_DESTROY_ENEMY_NUM` = 35, `PLAY_RECORD_MIR_DESTROY_ENEMY_NUM` = 36, `PLAY_RECORD_ALV_DESTROY_ENEMY_NUM` = 37, `PLAY_RECORD_ELI_DESTROY_ENEMY_NUM` = 38, `PLAY_RECORD_LOE_DESTROY_ENEMY_NUM` = 39 and 28 more

### Constants of PLAY_RECORD_DATA

`PLAY_RECORD_PARAMETER_ID_I_VALUE` = 0, `PLAY_RECORD_PARAMETER_ID_I_MIN` = 1, `PLAY_RECORD_PARAMETER_ID_S_NAME` = 3, `PLAY_RECORD_PARAMETER_ID_S_EXPLAIN` = 4, `PLAY_RECORD_PARAMETER_ID_I_CHECK_OPEN_CONDITION` = 5

### Constants of PLAY_TIME

`PLAY_TIME_PARAMATER_ID_CURRENT` = 0, `PLAY_TIME_PARAMATER_ID_TOTAL` = 1

### Constants of SCENARIO_FLAG

`SCENARIO_BITFLAG_TESTTEST` = 1, `SCENARIO_BITFLAG_MEP_070_020_0_FLAG` = 2, `SCENARIO_BITFLAG_MEP_070_021_0_FLAG` = 3, `SCENARIO_BITFLAG_MEP_210_050_A_FIND` = 4, `SCENARIO_BITFLAG_MEP_210_050_A_FAIL` = 5, `SCENARIO_BITFLAG_MEP_150_031_A_END` = 6, `SCENARIO_BITFLAG_MEP_150_031_B_END` = 7, `SCENARIO_BITFLAG_MEP_150_032_0_END` = 8, `SCENARIO_BITFLAG_MEP_320_030_A_END` = 9, `SCENARIO_BITFLAG_MEP_320_040_A_END` = 10, `SCENARIO_BITFLAG_MEP_320_050_A_END` = 11, `SCENARIO_BITFLAG_MEP_320_060_A_END` = 12, `SCENARIO_BITFLAG_MEP_320_030_B_END` = 13, `SCENARIO_BITFLAG_MEP_320_040_B_END` = 14, `SCENARIO_BITFLAG_MEP_320_050_B_END` = 15, `SCENARIO_BITFLAG_MEP_320_060_B_END` = 16, `SCENARIO_BITFLAG_ENABLE_GROWTH_AND_SKILL_MENU` = 17, `SCENARIO_BITFLAG_ENABLE_MONSTER_AND_ITEM_BOOK_MENU` = 18, `SCENARIO_BITFLAG_ENABLE_MENU_ITEM_LINK` = 19, `SCENARIO_BITFLAG_GIMMICK_ARM_GET_CARD_KEY` = 20, `SCENARIO_BITFLAG_GIMMICK_ARM_ELEVATOR_EXPLANATION` = 21, `SCENARIO_BITFLAG_GIMMICK_INS_CARD_KEY_USED` = 22, `SCENARIO_BITFLAG_EVENT_PLZ_TAIL_CUT` = 23, `SCENARIO_BITFLAG_MEP_420_020_END` = 24, `SCENARIO_BITFLAG_MEP_420_030_END` = 25, `SCENARIO_BITFLAG_GIMMICK_IND_SPI_002_TAPESTRY_OPEN` = 26, `SCENARIO_BITFLAG_MEP_530_011_B_END` = 27, `SCENARIO_BITFLAG_MEP_530_013_B_END` = 28, `SCENARIO_BITFLAG_MEP_530_015_B_END` = 29, `SCENARIO_BITFLAG_MEP_530_017_B_END` = 30, `SCENARIO_BITFLAG_MEP_532_010_B_END` = 31, `SCENARIO_BITFLAG_MEP_532_020_B_END` = 32, `SCENARIO_BITFLAG_MEP_532_030_B_END` = 33, `SCENARIO_BITFLAG_MEP_532_040_B_END` = 34, `SCENARIO_BITFLAG_MEP_532_045_B_END` = 35, `SCENARIO_BITFLAG_LOSE_BEFORE_BATTLE` = 36, `SCENARIO_BITFLAG_MEP_535_029_B_END` = 37, `SCENARIO_BITFLAG_MEP_535_030_B_END` = 38, `SCENARIO_BITFLAG_MEP_535_035_B_END` = 39, `SCENARIO_BITFLAG_GIMMICK_DUN_VAL_000_ROCK_FALL` = 40 and 668 more

### Constants of SCOPE_FLAG

`SCOPE_FLAG_SCRIPT_EXTEND` = 1

### Constants of SELF

`MYSELF` = 2147483647

### Constants of SE_EVENT

`EVENT_TYPE_NON` = 0, `EVENT_TYPE_CONTROL` = 1, `EVENT_TYPE_MUTE` = 2

### Constants of SE_MAP_CHANGE

`MAPCHANGE_TYPE_CONTINUE` = 0, `MAPCHANGE_TYPE_FADE` = 1

### Constants of SHOP_BUILD

`SHOP_BUILD_CATEGORY_TOOL` = 0, `SHOP_BUILD_CATEGORY_WEAPON` = 1, `SHOP_BUILD_CATEGORY_GUARD` = 2, `SHOP_BUILD_CATEGORY_ACCESSORY` = 3, `SHOP_BUILD_CATEGORY_COOKING` = 4

### Constants of SHOP_BUILD_PARAM

`SHOP_BUILD_PARAMETER_ID_POINT` = 0, `SHOP_BUILD_PARAMETER_ID_NEXT_POINT` = 1, `SHOP_BUILD_PARAMETER_ID_LEVEL` = 2, `SHOP_BUILD_PARAMETER_ID_BONUS` = 3, `SHOP_BUILD_PARAMETER_ID_BONUS_KIND` = 4, `SHOP_BUILD_PARAMETER_ID_NEXT_POINT_BY_LEVEL` = 5, `SHOP_BUILD_PARAMETER_ID_MAX_POINT` = 6, `SHOP_BUILD_PARAMETER_ID_MAX_NEXT_POINT` = 7, `SHOP_BUILD_PARAMETER_ID_MAX_LEVEL` = 8, `SHOP_BUILD_PARAMETER_ID_MAX_BONUS` = 9, `SHOP_BUILD_PARAMETER_ID_MIN_POINT` = 10, `SHOP_BUILD_PARAMETER_ID_MIN_NEXT_POINT` = 11, `SHOP_BUILD_PARAMETER_ID_MIN_LEVEL` = 12, `SHOP_BUILD_PARAMETER_ID_MIN_BONUS` = 13

### Constants of SHOP_TYPE

`SHOP_MENU_TYPE_TOOL` = 0, `SHOP_MENU_TYPE_WEAPON` = 1, `SHOP_MENU_TYPE_GUARD` = 2, `SHOP_MENU_TYPE_ACCESSORY` = 3, `SHOP_MENU_TYPE_COOK` = 4

### Constants of SKILL

`SKILL_INVALID` = 0, `SKILL_STRENGTH` = 1, `SKILL_STRENGTH2` = 2, `SKILL_STRENGTH3` = 3, `SKILL_STAMINA` = 4, `SKILL_STAMINA2` = 5, `SKILL_STAMINA3` = 6, `SKILL_AGILITY` = 7, `SKILL_AGILITY2` = 8, `SKILL_AGILITY3` = 9, `SKILL_INTELLIGENCE` = 10, `SKILL_INTELLIGENCE2` = 11, `SKILL_INTELLIGENCE3` = 12, `SKILL_MIND` = 13, `SKILL_MIND2` = 14, `SKILL_MIND3` = 15, `SKILL_DEXTERITY` = 16, `SKILL_DEXTERITY2` = 17, `SKILL_DEXTERITY3` = 18, `SKILL_VITALITY` = 19, `SKILL_VITALITY2` = 20, `SKILL_VITALITY3` = 21, `SKILL_SPIRIT` = 22, `SKILL_SPIRIT2` = 23, `SKILL_SPIRIT3` = 24, `SKILL_EXCEED` = 25, `SKILL_EXCEED2` = 26, `SKILL_EXCEED3` = 27, `SKILL_EXCEED_LINK` = 28, `SKILL_MAGIC_GUARD` = 29, `SKILL_WELL_GUARD` = 30, `SKILL_EARTH_GUARD` = 31, `SKILL_AQUA_GUARD` = 32, `SKILL_FIRE_GUARD` = 33, `SKILL_WIND_GUARD` = 34, `SKILL_LIGHT_GUARD` = 35, `SKILL_DARK_GUARD` = 36, `SKILL_ALL_GUARD` = 37, `SKILL_HP_GAIN` = 38, `SKILL_TP_GAIN` = 39 and 159 more

### Constants of SKILL_DATA

`SKILL_DATA_PARAMATER_ID_SP` = 0, `SKILL_DATA_PARAMATER_ID_PARAMATER_0` = 1, `SKILL_DATA_PARAMATER_ID_PARAMATER_1` = 2, `SKILL_DATA_PARAMATER_ID_PARAMATER_2` = 3, `SKILL_DATA_PARAMATER_ID_PARAMATER_3` = 4, `SKILL_DATA_PARAMATER_ID_NAME` = 5, `SKILL_DATA_PARAMATER_ID_EXPLAIN` = 6, `SKILL_DATA_PARAMATER_ID_TYPE` = 7, `SKILL_DATA_PARAMATER_ID_LINK_FLAG` = 8

### Constants of SLOT_ARTS

`PLAYER_SLOT_MAGICARTS_ID_NEUTRAL` = 0, `PLAYER_SLOT_MAGICARTS_ID_UP` = 1, `PLAYER_SLOT_MAGICARTS_ID_SIDE` = 2, `PLAYER_SLOT_MAGICARTS_ID_DOWN` = 3

### Constants of SLOT_PAGE

`PLAYER_SLOT_PAGE_NORMAL` = 0, `PLAYER_SLOT_PAGE_EXTENSION` = 1

### Constants of SLOT_SHORTCUT

`PLAYER_SLOT_SHORTCUT_ID_UP` = 0, `PLAYER_SLOT_SHORTCUT_ID_LEFT` = 1, `PLAYER_SLOT_SHORTCUT_ID_RIGHT` = 2, `PLAYER_SLOT_SHORTCUT_ID_DOWN` = 3

### Constants of STRATEGY

`BTL_STRATEGY_TARGET_NEAR` = 1, `BTL_STRATEGY_TARGET_SAME` = 2, `BTL_STRATEGY_TARGET_DIFFERENT` = 3, `BTL_STRATEGY_TARGET_PROTECT` = 4, `BTL_STRATEGY_TARGET_DANGEROUS` = 5, `BTL_STRATEGY_TARGET_MANY` = 6, `BTL_STRATEGY_TARGET_REDUCE` = 7, `BTL_STRATEGY_TARGET_MAGIC` = 8, `BTL_STRATEGY_ACTION_ENTRUST` = 9, `BTL_STRATEGY_ACTION_MAGIC_ARTS` = 10, `BTL_STRATEGY_ACTION_ONLY_MAGIC` = 11, `BTL_STRATEGY_ACTION_HEAL_PRIORITY` = 12, `BTL_STRATEGY_ACTION_HEAL_DEVOTE` = 13, `BTL_STRATEGY_ACTION_DEFENSE` = 14, `BTL_STRATEGY_HP_CARELESS` = 15, `BTL_STRATEGY_HP_25` = 16, `BTL_STRATEGY_HP_50` = 17, `BTL_STRATEGY_HP_75` = 18, `BTL_STRATEGY_TP_CARELESS` = 19, `BTL_STRATEGY_TP_25` = 20, `BTL_STRATEGY_TP_50` = 21, `BTL_STRATEGY_TP_75` = 22, `BTL_STRATEGY_TP_UNUSED` = 23, `BTL_STRATEGY_LINK_ACTIVE` = 24, `BTL_STRATEGY_LINK_PASSIVE` = 25, `BTL_STRATEGY_LINK_SMALL` = 26, `BTL_STRATEGY_LINK_AUTO` = 27, `BTL_STRATEGY_LINK_NONE` = 28, `BTL_STRATEGY_SLAVE_ENTRUST` = 29, `BTL_STRATEGY_SLAVE_MAGIC_ARTS` = 30, `BTL_STRATEGY_SLAVE_HEAL_PRIORITY` = 31, `BTL_STRATEGY_SLAVE_BEHIND` = 32, `BTL_STRATEGY_ITEM_ENABLE` = 33, `BTL_STRATEGY_ITEM_DISABLE` = 34

### Constants of STRATEGY_KIND

`BTL_STRATEGY_KIND_TARGET` = 0, `BTL_STRATEGY_KIND_ACTION` = 1, `BTL_STRATEGY_KIND_HP` = 2, `BTL_STRATEGY_KIND_TP` = 3, `BTL_STRATEGY_KIND_LINK` = 4, `BTL_STRATEGY_KIND_SLAVE` = 5, `BTL_STRATEGY_KIND_ITEM` = 6

### Constants of STRING_FADE

`CONTROL_STRING_FADE_TYPE_NONE` = 0, `CONTROL_STRING_FADE_TYPE_IN` = 1, `CONTROL_STRING_FADE_TYPE_OUT` = 2

### Constants of SUSPEND

`SI_FRAME` = 1, `SI_DIR` = 2, `SI_MOVE` = 3, `SI_LOADCOMPLETE` = 4, `SI_FADE` = 5, `SI_SLEEP` = 6, `SI_STREAM` = 7, `SI_GAMESTATE` = 8, `SI_WINDOW` = 9, `SI_ENVIRONMENT` = 10, `SI_MOTION` = 11, `SI_TRUE` = 12, `SI_FALSE` = 13, `SI_THREAD` = 14, `SI_EVENT` = 15, `SI_RTSTREAMREADY` = 16, `SI_BTL_ENTRY` = 17

### Constants of SYSTEM_WINDOW_FLAG

`SWF_DEFAULT` = 0, `SWF_NO_INPUT_CLOSE` = 1, `SWF_NO_CANCEL` = 2, `SWF_NO_PFONT` = 4, `SWF_BASE_POSITION_TOP` = 64, `SWF_BASE_POSITION_BOTTOM` = 128, `SWF_BASE_POSITION_LEFT` = 256, `SWF_BASE_POSITION_RIGHT` = 512, `SWF_MESSAGE_ALIGN_CENTER` = 1024, `SWF_MESSAGE_ALIGN_RIGHT` = 2048, `SWF_SELECT_ITEM_ALIGN_CENTER` = 4096, `SWF_ALIGN_CENTER` = 5120, `SWF_SELECT_ITEM_ALIGN_RIGHT` = 8192, `SWF_ALIGN_RIGHT` = 10240, `SWF_NO_LINE_LOOP` = 65536, `SWF_NO_PAGE_LOOP` = 131072, `SWF_NO_INPUT_NEXT_PAGE` = 262144, `SWF_FIX_SIZE_X` = 1048576, `SWF_FIX_SIZE_Y` = 2097152, `SWF_FIX_SIZE` = 3145728, `SWF_UPDATE_STATE_PAUSE` = 4194304, `SWF_ADJUST_SAFE_SCREEN` = 8388608, `SWF_NOT_PLAY_SE` = 16777216, `SWF_PLAY_ENTER_SE_ON_CLOSE` = 33554432, `SWF_WRAPPING` = 67108864, `SWF_MESSAGE_ALIGN_TOP_FLUSH` = 134217728

### Constants of TRANSFORM

`TRANSFORM_ID_ARM_L` = 10344, `TRANSFORM_ID_ARM_R` = 10345, `TRANSFORM_ID_CENTER_C` = 10346, `TRANSFORM_ID_FOOT_L` = 10361, `TRANSFORM_ID_FOOT_R` = 10362, `TRANSFORM_ID_HAND_L` = 10365, `TRANSFORM_ID_HAND_R` = 10366, `TRANSFORM_ID_HEAD1_C` = 10367, `TRANSFORM_ID_HIPS_C` = 10374, `TRANSFORM_ID_LEG_L` = 10411, `TRANSFORM_ID_LEG_R` = 10412, `TRANSFORM_ID_NECK1_C` = 10413, `TRANSFORM_ID_SHOULDER_L` = 10445, `TRANSFORM_ID_SHOULDER_R` = 10446, `TRANSFORM_ID_SPINE1_C` = 10447, `TRANSFORM_ID_SPINE2_C` = 10448, `TRANSFORM_ID_TOEBASE_TIP_L` = 10449, `TRANSFORM_ID_TOEBASE_TIP_R` = 10450, `TRANSFORM_ID_UPLEG_L` = 10454, `TRANSFORM_ID_UPLEG_R` = 10455, `TRANSFORM_ID_ABONE` = 10514, `TRANSFORM_ID_KK_L` = 10516, `TRANSFORM_ID_KK_R` = 10517, `TRANSFORM_ID_DOWN00_FT` = 11112, `TRANSFORM_ID_LEFT00_FT` = 11113, `TRANSFORM_ID_RIGHT00_FT` = 11114, `TRANSFORM_ID_UP00_FT` = 11116, `TRANSFORM_ID_EX_TIP1_1_F` = 16673, `TRANSFORM_ID_TIP_BAK_000` = 20961, `TRANSFORM_ID_TIP_GRD_000` = 21011

### Constants of UNIT_FLAG

`BTL_UNIT_FLAG_GENERAL` = 0, `BTL_UNIT_FLAG_GENERAL_RESERVE_PERSONAL_SUPPORT` = 1, `BTL_UNIT_FLAG_GENERAL_EXECUTE_PERSONAL_SUPPORT` = 2, `BTL_UNIT_FLAG_GENERAL_AI_PANIC` = 3, `BTL_UNIT_FLAG_GENERAL_AI_RESET_WAIT` = 4, `BTL_UNIT_FLAG_GENERAL_KEY_ASIGN` = 5, `BTL_UNIT_FLAG_GENERAL_KEY_ASIGN_ROLL` = 6, `BTL_UNIT_FLAG_GENERAL_CO_ATTACK_COMEBACK_FIELD` = 7, `BTL_UNIT_FLAG_GENERAL_CONCENTRATION_AVOID` = 8, `BTL_UNIT_FLAG_GENERAL_AI_MYSTIC_RESTRAIN` = 9, `BTL_UNIT_FLAG_GENERAL_AI_RELAX_RESTRAIN` = 10, `BTL_UNIT_FLAG_GENERAL_AI_SUPER_ARMOR` = 11, `BTL_UNIT_FLAG_PC_JUR` = 100, `BTL_UNIT_FLAG_PC_JUR_MA_N_00_EX` = 101, `BTL_UNIT_FLAG_PC_JUR_MA_N_04_EX` = 102, `BTL_UNIT_FLAG_PC_JUR_MA_N_01_EX` = 103, `BTL_UNIT_FLAG_PC_JUR_MA_N_02_EX` = 104, `BTL_UNIT_FLAG_PC_JUR_MA_N_03_EX` = 105, `BTL_UNIT_FLAG_PC_JUR_MA_N_06_EX` = 106, `BTL_UNIT_FLAG_PC_JUR_MA_N_07_EX` = 107, `BTL_UNIT_FLAG_PC_JUR_MA_A_04_EX` = 108, `BTL_UNIT_FLAG_PC_JUR_PERSONAL_SUPPORT_ANTI_POWER` = 109, `BTL_UNIT_FLAG_PC_JUR_MA_CO_N_00_FINISH` = 110, `BTL_UNIT_FLAG_PC_JUR_MA_CO_N_01_FINISH` = 111, `BTL_UNIT_FLAG_PC_JUR_MA_CO_N_02_FINISH` = 112, `BTL_UNIT_FLAG_PC_JUR_MA_CO_N_03_FINISH` = 113, `BTL_UNIT_FLAG_PC_MIR` = 200, `BTL_UNIT_FLAG_PC_MIR_MA_N_00_EX` = 201, `BTL_UNIT_FLAG_PC_MIR_MA_N_04_EX` = 202, `BTL_UNIT_FLAG_PC_MIR_MA_N_03_EX` = 203, `BTL_UNIT_FLAG_PC_MIR_MA_N_07_EX` = 204, `BTL_UNIT_FLAG_PC_MIR_AI_MA_DIVERGENCE_SHIFT_ARTS` = 205, `BTL_UNIT_FLAG_PC_MIR_MA_CO_N_00_FINISH` = 206, `BTL_UNIT_FLAG_PC_MIR_N_06_CHARGE` = 207, `BTL_UNIT_FLAG_PC_MIR_MA_N_08_EX` = 208, `BTL_UNIT_FLAG_PC_MIR_MA_A_04_FIRST` = 209, `BTL_UNIT_FLAG_PC_ALV` = 300, `BTL_UNIT_FLAG_PC_ALV_AI_CHARGE` = 301, `BTL_UNIT_FLAG_PC_ELI` = 400, `BTL_UNIT_FLAG_PC_ELI_TIPO_FORCE_SEPARATE` = 401 and 25 more

### Constants of UNIT_ID

`BTL_UNIT_PC_JUR` = 1, `BTL_UNIT_PC_MIR` = 2, `BTL_UNIT_PC_ALV` = 3, `BTL_UNIT_PC_ELI` = 4, `BTL_UNIT_PC_LOE` = 5, `BTL_UNIT_PC_REI` = 6, `BTL_UNIT_ENPC_TIP` = 13, `BTL_UNIT_ENPC_GAI_000` = 14, `BTL_UNIT_ENPC_MUS_000` = 15, `BTL_UNIT_ENPC_NAH_000` = 16, `BTL_UNIT_ENPC_JIL_000` = 17, `BTL_UNIT_ENPC_WNG_000` = 18, `BTL_UNIT_ENPC_AGU_000` = 19, `BTL_UNIT_ENPC_PLZ_000` = 20, `BTL_UNIT_ENPC_JAO_000` = 21, `BTL_UNIT_ENPC_IVA_000` = 22, `BTL_UNIT_ENPC_MXW_000` = 23, `BTL_UNIT_ENPC_SER_000` = 24, `BTL_UNIT_ENPC_BOL_000` = 25, `BTL_UNIT_MON_OCT_000` = 26, `BTL_UNIT_MON_BUT_000` = 27, `BTL_UNIT_MON_WOR_000` = 28, `BTL_UNIT_MON_FTI_000` = 29, `BTL_UNIT_MON_WDR_000` = 30, `BTL_UNIT_MON_WDR_001` = 31, `BTL_UNIT_MON_BGO_000` = 32, `BTL_UNIT_MON_BGO_001` = 33, `BTL_UNIT_MON_BUL_000` = 34, `BTL_UNIT_MON_BRO_000` = 35, `BTL_UNIT_MON_EDR_000` = 36, `BTL_UNIT_MON_GHA_000` = 37, `BTL_UNIT_MON_BHO_000` = 38, `BTL_UNIT_MON_WCA_000` = 39, `BTL_UNIT_MON_TSK_000` = 40, `BTL_UNIT_MON_RGO_000` = 41, `BTL_UNIT_CHR_HLP_000` = 42, `BTL_UNIT_CHR_HLP_001` = 43, `BTL_UNIT_CHR_HLP_002` = 44, `BTL_UNIT_CHR_HLP_003` = 45, `BTL_UNIT_CHR_HLP_004` = 46 and 310 more

### Constants of UNIT_VAR

`BTL_UNIT_VAR_GENERAL` = 0, `BTL_UNIT_VAR_GENERAL_MA_RANGE` = 1, `BTL_UNIT_VAR_GENERAL_RELAX` = 2, `BTL_UNIT_VAR_PC_JUR` = 100, `BTL_UNIT_VAR_PC_MIR` = 200, `BTL_UNIT_VAR_PC_MIR_NEGATIVE_HOLDER_COUNT` = 201, `BTL_UNIT_VAR_PC_ALV` = 300, `BTL_UNIT_VAR_PC_ALV_CHARGE_TYPE` = 301, `BTL_UNIT_VAR_PC_ALV_AI_CHARGE_COUNT` = 302, `BTL_UNIT_VAR_PC_ELI` = 400, `BTL_UNIT_VAR_PC_LOE` = 500, `BTL_UNIT_VAR_PC_REI` = 600, `BTL_UNIT_VAR_PC_RESERVED_0` = 700, `BTL_UNIT_VAR_PC_RESERVED_1` = 800, `BTL_UNIT_VAR_PC_RESERVED_2` = 900, `BTL_UNIT_VAR_PC_RESERVED_3` = 1000, `BTL_UNIT_VAR_PC_RESERVED_4` = 1100, `BTL_UNIT_VAR_PC_RESERVED_5` = 1200, `BTL_UNIT_VAR_AQUABALL_COUNT` = 1300, `BTL_UNIT_VAR_AQUABALL_EFFECT_ID` = 1301, `BTL_UNIT_VAR_ENPC_MXW_ELEMENT` = 1310, `BTL_UNIT_VAR_ENPC_JAO_MYSTIC_TARGET` = 1320, `BTL_UNIT_VAR_MON_RGO_ELEMENT` = 1330, `BTL_UNIT_VAR_MON_BHO_HEAD_DAMAGE` = 1340

### Constants of VARIABLE_SET

`MENU_VARIABLE_SET_TARGET_ARGUMENT` = 0, `MENU_VARIABLE_SET_TARGET_RESULT` = 1

### Constants of WIDGET_F

`MENU_WIDGET_PARAM_F_FADE_ALPHA` = 0, `MENU_WIDGET_PARAM_F_PARTS_ANIMATION_PLAY_RANGE_BEGIN` = 1, `MENU_WIDGET_PARAM_F_PARTS_ANIMATION_PLAY_RANGE_END` = 2

### Constants of WIDGET_FADE

`MENU_WIDGET_FADE_TYPE_NONE` = 0, `MENU_WIDGET_FADE_TYPE_IN` = 1, `MENU_WIDGET_FADE_TYPE_OUT` = 2

### Constants of WIDGET_I

`MENU_WIDGET_PARAM_I_PAUSE` = 0, `MENU_WIDGET_PARAM_I_HIDE` = 1, `MENU_WIDGET_PARAM_I_ORIGINAL` = 2, `MENU_WIDGET_PARAM_I_INSTANCE` = 3, `MENU_WIDGET_PARAM_I_UPDATE_CORDINATE_USER_MANUAL` = 4, `MENU_WIDGET_PARAM_I_LOAD_COMPLETE` = 5, `MENU_WIDGET_PARAM_I_ENABLE_MODEL` = 6, `MENU_WIDGET_PARAM_I_USED_MODEL` = 7, `MENU_WIDGET_PARAM_I_RENDER_PRIORITY` = 8, `MENU_WIDGET_PARAM_I_MOTION_END_DEFAULT_CHANNEL` = 9, `MENU_WIDGET_PARAM_I_RENDER_PASS_2D` = 10, `MENU_WIDGET_PARAM_I_RENDER_PASS_BACKGROUND` = 11, `MENU_WIDGET_PARAM_I_FOLLOW_PARENT_FADE_ALPHA` = 12, `MENU_WIDGET_PARAM_I_FOLLOW_PARENT_HIDE` = 13, `MENU_WIDGET_PARAM_I_USED_DEFINITION` = 14, `MENU_WIDGET_PARAM_I_ENABLE_DEFINITION` = 15, `MENU_WIDGET_PARAM_I_USED_BODY_RESOURCE` = 16, `MENU_WIDGET_PARAM_I_PARENT_ID` = 17, `MENU_WIDGET_PARAM_I_USED_PARENT` = 18, `MENU_WIDGET_PARAM_I_ORIGINAL_ID` = 19, `MENU_WIDGET_PARAM_I_NUM_PARTS` = 20, `MENU_WIDGET_PARAM_I_ENABLE_PARTS_ANIMATION_PLAY_RANGE` = 21

### Constants of WIDGET_V

`MENU_WIDGET_PARAM_V_NONE` = 0, `MENU_WIDGET_PARAM_V_POSITION` = 1, `MENU_WIDGET_PARAM_V_ROTATE` = 2, `MENU_WIDGET_PARAM_V_SCALE` = 3

### Constants of WORLD_MAP_DATA

`WORLD_MAP_DATA_PARAMETER_ID_ICON_BEGIN` = 0, `WORLD_MAP_DATA_PARAMETER_ID_ICON_NAME` = 1, `WORLD_MAP_DATA_PARAMETER_ID_ICON_CATEGORY` = 2, `WORLD_MAP_DATA_PARAMETER_ID_ICON_LOCATOR_NO` = 3, `WORLD_MAP_DATA_PARAMETER_ID_ICON_IMAGE_FILE` = 4, `WORLD_MAP_DATA_PARAMETER_ID_ICON_EXPLAIN` = 5, `WORLD_MAP_DATA_PARAMETER_ID_ICON_LOCATION_ID` = 6, `WORLD_MAP_DATA_PARAMETER_ID_ICON_WORLD_TYPE` = 7, `WORLD_MAP_DATA_PARAMETER_ID_ICON_IS_OPEN` = 8, `WORLD_MAP_DATA_PARAMETER_ID_GATE_BEGIN` = 100, `WORLD_MAP_DATA_PARAMETER_ID_GATE_NAME` = 101, `WORLD_MAP_DATA_PARAMETER_ID_GATE_LOCATOR_NO` = 102, `WORLD_MAP_DATA_PARAMETER_ID_GATE_CHANGE_MAP_ID` = 103, `WORLD_MAP_DATA_PARAMETER_ID_GATE_CHANGE_MAP_POSITION_X` = 104, `WORLD_MAP_DATA_PARAMETER_ID_GATE_CHANGE_MAP_POSITION_Y` = 105, `WORLD_MAP_DATA_PARAMETER_ID_GATE_CHANGE_MAP_POSITION_Z` = 106, `WORLD_MAP_DATA_PARAMETER_ID_GATE_CHANGE_MAP_DIRECTION` = 107, `WORLD_MAP_DATA_PARAMETER_ID_GATE_CHANGE_MAP_CAMERA_BASE` = 108, `WORLD_MAP_DATA_PARAMETER_ID_GATE_CHANGE_MAP_CAMERA_DIRECTION` = 109, `WORLD_MAP_DATA_PARAMETER_ID_GATE_IS_OPEN` = 110
