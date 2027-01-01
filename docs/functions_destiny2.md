# Functions of the scripts: Tales of Destiny 2

Made by `tools/function_docs.py`; change `hosts/signatures.txt` or `hosts/arguments.txt` instead of this file.

- **(guess)**: the name is only concluded from what the scripts pass. Without it, it comes from the game's code
  or from what the function is known to do.
- **[argument]**, **optional**: some calls leave it out.
- **often**: the most common numbers in the scripts. **unknown**: nothing points to a meaning.
- **address**: the script passes `&variable` or an array.

The scripts use 39 of the functions, with 97 arguments: 67 known, 12 guessed, 18 unknown.

Contents: [used functions](#used-functions), [other functions](#other-functions), [constants](#constants)

## Used functions

### open_message

`open_message(window, arg2, title, text, ...)`

No. 1. Returns `void`. Called 1,571 times in Destiny 2.

1. `window` (int): window; often 0, 1
2. `arg2` (int): unknown; often 0, 2, 1
3. `title` (text): title above the text
4. `text` (text): text
5. further arguments: the values for the placeholders in the text

### wait

`wait(wait, value)`

No. 2. Returns `void`. Called 2,674 times in Destiny 2.

1. `wait` (int): what is waited for; one of [WAIT](#constants-of-wait)
2. `value` (int): depends on argument 1; often 0, 60, 1, 30, 32, 40

### exec_local

`exec_local(callback, ...)`

No. 3. Returns `int`: thread handle. Called 141 times in Destiny 2.

1. `callback` (int): function that is started as a thread or called later; often 10001, 10002, 10003, 10004, 10005, 10006
2. further arguments: given to the started function

### create_image

`create_image(image, picture, chara_id)`

No. 4. Returns `int`: image handle. Called 234 times in Destiny 2.

1. `image` (int): image handle; often -1
2. `picture` (address): picture
3. `chara_id` (int): character; often 0, 1, 2, 3, 4, 5

### create_sprite

`create_sprite(sprite, image, arg3, flags, x, y, arg7, arg8, arg9, arg10, frames)`

No. 5. Returns `int`: sprite handle. Called 303 times in Destiny 2.

1. `sprite` (int): sprite handle; often -1
2. `image` (int): image handle
3. `arg3` (int): unknown; often -1, 8
4. `flags` (int): flags (guess); often 16, -1, 140, 32, 48, 96
5. `x` (int): position on the x axis (guess); often 0
6. `y` (int): height (guess); often 0
7. `arg7` (int): unknown; often -1
8. `arg8` (int): unknown; often -1
9. `arg9` (int): unknown; often 0
10. `arg10` (int): unknown; often 0
11. `frames` (int): duration in frames (guess); often 30, 15

### delete_image

`delete_image(image, frames)`

No. 6. Returns `void`. Called 296 times in Destiny 2.

1. `image` (int): image handle; often 1, 0
2. `frames` (int): duration in frames; often 30, 0

### delete_sprite

`delete_sprite(sprite, frames)`

No. 7. Returns `void`. Called 81 times in Destiny 2.

1. `sprite` (type unknown): sprite handle
2. `frames` (int): duration in frames; often 0, 30

### get_quiz

`get_quiz()`

No. 8. Called 321 times in Destiny 2.

### rand

`rand(max)`

No. 9. Returns `int`: random part. Called 28 times in Destiny 2.

1. `max` (int): highest value; often 0, 3, 5, 125

### get_chara_name

`get_chara_name(chara_id)`

No. 10. Returns `char *`: chara name. Called 42 times in Destiny 2.

1. `chara_id` (int): character; often 1, 3, 4, 5, 2, 6

### get_item_name

`get_item_name(item_id)`

No. 11. Returns `char *`: item name. Called 12 times in Destiny 2.

1. `item_id` (int): item; often 1

### select

`select(arg1, x, y, count, cursor, arg6, arg7, [arg8], [arg9], [arg10], [arg11], [arg12], [arg13], [arg14], [arg15])`

No. 12. Returns `int`: choice. Called 238 times in Destiny 2.

1. `arg1` (int): unknown; often 1, 0, 2
2. `x` (int): position on the x axis; often 0, 80, 128, 40
3. `y` (int): height; often 96, 64, 0, 80, 128, 32
4. `count` (int): number of entries; often 4, 6, 2, 10
5. `cursor` (int): cursor; often 1, 0
6. `arg6` (text): unknown
7. `arg7` (text): unknown
8. `arg8` (text): unknown; optional
9. `arg9` (text): unknown; optional
10. `arg10` (text): unknown; optional
11. `arg11` (text): unknown; optional
12. `arg12` (text): unknown; optional
13. `arg13` (text): unknown; optional
14. `arg14` (text): unknown; optional
15. `arg15` (text): unknown; optional

### close_window

`close_window(window)`

No. 13. Returns `void`. Called 249 times in Destiny 2.

1. `window` (int): window; often 2, 0

### animate_sprite

`animate_sprite(sprite, member, from, to, frames)`

No. 15. Returns `void`. Called 392 times in Destiny 2.

1. `sprite` (int): sprite handle (guess)
2. `member` (int): member (guess); often 1, 2, 3, 4, 5, 6
3. `from` (int): address of a camera position (guess); often 0x20000000, 0x10000000, 0, 2048, 255, 7
4. `to` (int): to (guess); often 192, 128, 0x10000000, 0, 2880
5. `frames` (int): duration in frames (guess); often 0, 180, 300, 30

### input_answer

`input_answer(text, x, y, arg4, answer)`

No. 18. Returns `int`: is right. Called 20 times in Destiny 2.

1. `text` (text): text
2. `x` (int): position on the x axis; often 0
3. `y` (int): height; often 64, 0
4. `arg4` (text): unknown
5. `answer` (text): answer

### pack_rect

`pack_rect(x, y, width, height)`

No. 19. Returns `int`: rect. Called 323 times in Destiny 2.

1. `x` (int): position on the x axis; often 0
2. `y` (int): height; often 0
3. `width` (int): width; often 16, 0, 320
4. `height` (int): height; often 16, 0, 224

### start_timer

`start_timer(time, warn_time)`

No. 22. Returns `void`. Called 261 times in Destiny 2.

1. `time` (int): time; often 300, 1800, 3600, 600
2. `warn_time` (int): frames before the end at which it warns (guess); often 120, 300, 600

### stop_timer

`stop_timer()`

No. 23. Returns `void`. Called 261 times in Destiny 2.

### open_window

`open_window(window, flags, x, y, width, height, text, ...)`

No. 32. Called 244 times in Destiny 2.

1. `window` (int): window; often 2
2. `flags` (int): flags (guess); often 8192, 0, 4, 8212
3. `x` (int): position on the x axis; often 0, 128, 32, 480
4. `y` (int): height; often 350, 240, 128, 32, 16
5. `width` (int): width; often 640, 384, 256, 312, 576
6. `height` (int): height; often 32, 192, 256, 400, 80
7. `text` (text): text
8. further arguments: the values for the placeholders in the text

### finish

`finish(result)`

No. 33. Returns `void`. Called 21 times in Destiny 2.

1. `result` (int): result; often 0

### sprintf

`sprintf(text, format, ...)`

No. 34. Called 246 times in Destiny 2.

1. `text` (address): text, filled in by the function
2. `format` (text): text with printf placeholders such as %d and %s
3. further arguments: the values for the placeholders in the text

### pick_random_items

`pick_random_items(item_ids, count, category)`

No. 37. Called 19 times in Destiny 2.

1. `item_ids` (address): item ids, filled in by the function
2. `count` (int): number of entries; often 4, 1
3. `category` (int): category; often 65536

### strcmp

`strcmp(text1, text2)`

No. 38. Called 20 times in Destiny 2.

1. `text1` (text): text
2. `text2` (text): text

### relocate

`relocate(160, stride, count, base)`

No. 40. Returns `void`. Called 447 times in Destiny 2.

1. `160` (type unknown): 160 (guess)
2. `stride` (int): stride; often 4
3. `count` (int): number of entries; often 8, 2, 4, 6
4. `base` (type unknown): base

### reset_score

`reset_score()`

No. 42. Returns `void`. Called 19 times in Destiny 2.

### get_thread_count

`get_thread_count()`

No. 43. Returns `int`: thread count. Called 20 times in Destiny 2.

### get_party_index

`get_party_index(chara_id)`

No. 44. Returns `int`: place in the party. Called 4 times in Destiny 2.

1. `chara_id` (int): character; often 0

### get_flag

`get_flag(flag_no)`

No. 45. Returns `int`: flag. Called 34 times in Destiny 2.

1. `flag_no` (int): number of the flag; often 0, 1, 2, 3, 4, 5

### set_flag

`set_flag(flag_no)`

No. 46. Returns `void`. Called 18 times in Destiny 2.

1. `flag_no` (int): number of the flag; often 0, 1, 2, 3, 4, 5

### count_answer

`count_answer(is_right)`

No. 47. Returns `void`. Called 253 times in Destiny 2.

1. `is_right` (type unknown): is right

### check_title

`check_title(chara_id, title)`

No. 48. Called 4 times in Destiny 2.

1. `chara_id` (int): character; often 1
2. `title` (int): title above the text; often 115, 116

### add_title

`add_title(chara_id, title)`

No. 49. Called 2 times in Destiny 2.

1. `chara_id` (int): character; often 1
2. `title` (int): title above the text

### get_title_name

`get_title_name(title)`

No. 50. Returns `char *`: title name. Called 2 times in Destiny 2.

1. `title` (int): title above the text

### memset

`memset(buffer, value, size)`

No. 51. Returns `void`. Called 643 times in Destiny 2.

1. `buffer` (address): address of memory, filled in by the function
2. `value` (int): new value; often 0
3. `size` (int): size in bytes; often 28, 84

### se_play

`se_play(se_id)`

No. 53. Returns `void`. Called 7 times in Destiny 2.

1. `se_id` (int): se id; often 2

### se_stop

`se_stop()`

No. 54. Returns `void`. Called 7 times in Destiny 2.

### get_image_width

`get_image_width(image)`

No. 60. Returns `int`: width. Called 57 times in Destiny 2.

1. `image` (type unknown): image handle

### get_image_height

`get_image_height(image)`

No. 61. Returns `int`: height. Called 57 times in Destiny 2.

1. `image` (type unknown): image handle

### shuffle

`shuffle(list, size, count)`

No. 62. Returns `void`. Called 18 times in Destiny 2.

1. `list` (address): list, filled in by the function
2. `size` (type unknown): size in bytes
3. `count` (int): number of entries

## Other functions

No script calls these.

| No. | Call | |
|---|---|---|
| 39 | `memcpy(buffer, source, size)` |  |
| 41 | `print_error()` | returns `void` |
| 52 | `memmove(buffer, source, size)` | returns `void` |

## Constants

Longer lists are in `hosts/xillia_constants.txt`.

### Constants of WAIT

`WAIT_CLOCK` = 1, `WAIT_ID` = 2
