"""Writes hosts/xillia_constants.txt from a C#-style listing of the PC game's types (Il2CppDumper or similar).

constants.py LISTING
"""
import re
import sys
from pathlib import Path

# enum of the game: short name used in hosts/signatures.txt
ENUMS = {
    "BTL_UNIT_PARAM_ID": "PARAM", "BTL_UNIT_STATE": "STATE", "BTL_UNIT_MOTION": "MOTION", "BTL_UNIT_KIND": "KIND", "BTL_UNIT_OPERATION": "OPERATION",
    "BTL_UNIT_LIVE": "LIVE", "BTL_UNIT_LINK": "LINK", "BTL_UNIT_AI_REQUEST": "AI_REQUEST", "BTL_UNIT_AUTO_MOVE_TYPE": "AUTO_MOVE",
    "BTL_ENCOUNTER_TYPE": "ENCOUNTER", "BTL_CAMERA_FIX": "CAMERA_FIX", "BTL_SCRIPT_INTERRUPT_REASON": "REASON", "BTL_UNIT_FLAG": "UNIT_FLAG",
    "BTL_UNIT_VAR": "UNIT_VAR", "INTERRUPT_KIND": "INTERRUPT", "INTERRUPT_SCOPE_MSG": "SCOPE_MSG", "GameState.State": "GAMESTATE", "GADGET_FLAG": "GADGET_FLAG",
    "eBTL_EFF_PARAM": "EFFECT_PARAM", "eBTL_EFF_GET_PARAM": "EFFECT_GET", "eBTL_EFF_GROUP_SET_PARAM": "GROUP_SET", "eBTL_EFF_GROUP_GET_PARAM": "GROUP_GET",
    "eBTL_EFF_DELETE_TYPE": "DELETE_TYPE", "CHARA_PARAM_ID": "CHARA_PARAM", "BTL_STATE": "BATTLE_STATE", "EMOTIONAL_BALLOON_KIND": "BALLOON",
    "BTL_AS_CONDITION_KIND": "CONDITION", "BTL_ELEMENT": "ELEMENT", "BTL_MA_KIND": "ARTS_KIND", "BTL_MA_SUB_PARAM": "SUB_PARAM", "BTL_RANK": "RANK",
    "EPartyParamaterID": "PARTY_PARAM", "BTL_MA_ID": "ARTS", "BTL_UNIT_ID": "UNIT_ID", "BTL_EG_ID": "ENEMY_GROUP", "SCENARIO_BITFLAG": "SCENARIO_FLAG",
    "ECharacterId": "CHARA", "SUSPEND_ID": "SUSPEND",
    "eBTL_EFFECT_LABEL": "EFFECT_LABEL", "BTL_AS_ID": "ATTACK_STATUS", "BTL_UNIT_CP": "CANCEL_POINT", "TRANSFORM_ID": "TRANSFORM", "MOTION_CHANNEL": "MOTION_CHANNEL",
    "MAP_ACTINFO": "ACTINFO", "EButtonId": "BUTTON", "BTL_DISABLE_INPUT": "DISABLE_INPUT", "BTL_IF_INFORMATION_KIND": "INFORMATION_KIND",
    "BTL_IF_INFORMATION_ICON_TYPE": "INFORMATION_ICON", "ESkillLabel": "SKILL", "EPlayerStatusID": "PLAYER_STATUS", "Window.ESYSTEM_WINDOW_FLAG": "SYSTEM_WINDOW_FLAG",
    "eBTL_EFF_COLOR_PATTERN": "COLOR_PATTERN", "eBTL_STENCIL_ORDER_KIND": "STENCIL_ORDER", "eBTL_STENCIL_REG_KIND": "STENCIL_REGISTER",
    "eBTL_EFF_GROUP_COMMAND_KIND": "GROUP_COMMAND", "BOLabelATEnumFormat": "COL_LABEL",
    # menus
    "EMenuControlType": "MENU_CONTROL", "EMenuControlParameterInteger": "CONTROL_I", "EMenuControlParameterReal": "CONTROL_F", "EMenuControlParameterString": "CONTROL_S",
    "EMenuWidgetParamterInteger": "WIDGET_I", "EMenuWidgetParamterReal": "WIDGET_F", "EMenuWidgetParamterString": "WIDGET_S", "EMenuWidgetParamterVector": "WIDGET_V",
    "EMenuWidgetParamterMatrix": "WIDGET_M", "EMenuWidgetPrimitiveMakerParameterInteger": "MAKER_I", "EMenuWidgetPrimitiveMakerParameterReal": "MAKER_F",
    "EMenuWidgetPrimitiveShaderType": "MENU_SHADER", "EMenuWidgetPrimitiveBlendSet": "MENU_BLEND", "EMenuWidgetPrimitiveRenderPassType": "MENU_RENDER_PASS",
    "EMenuEnvironment": "MENU_ENV", "EMenuEnvironmentReal": "MENU_ENV_F", "EMenuEnvironmentString": "MENU_ENV_S", "EMenuEnvironmentPackColor": "MENU_ENV_COLOR",
    "EMenuCameraReal": "MENU_CAMERA", "EMenuFocusParameterInteger": "MENU_FOCUS_I", "EMenuFocusCursorMoveType": "CURSOR_MOVE", "EMenuGadgetParamterInteger": "MENU_GADGET_I",
    "EControlStringFadeType": "STRING_FADE", "EMenuWidgetFadeType": "WIDGET_FADE", "EControlListMoveRequest": "LIST_MOVE", "EMenuVariableSetTarget": "VARIABLE_SET",
    "EMenuCommandInput": "COMMAND_INPUT", "EMenuGrowthPermissionListMaker": "PERMISSION_LIST", "EMenuGrowthModelArrowCommand": "GROWTH_ARROW",
    "EMenuGrowthParameterIntegerID": "GROWTH_I", "EMenuGrowthParameterRealID": "GROWTH_F", "EGrowthLearnDataParamaterId": "GROWTH_LEARN",
    "EGrowthModelDataListNodeInteger": "GROWTH_NODE_I", "EGrowthModelDataListSkillNodeInteger": "GROWTH_SKILL_NODE_I", "EPlayerStatusGrowthFlagID": "GROWTH_RELEASE",
    "EPlayerStatusGrowthFixedParameterInteger": "GROWTH_FIXED_I", "EPlayerStatusGrowthVariableParameterInteger": "GROWTH_VARIABLE_I",
    "EPlayerStatusGrowthOrbParameterInteger": "GROWTH_ORB_I", "EMenuBattleDatabaseID": "MENU_DATABASE", "EMenuMagicArtsDataParamaterID": "MENU_ARTS",
    "EMenuStrategyDataParamaterID": "MENU_STRATEGY", "EMenuUnitStatusDataParamaterID": "MENU_UNIT", "EEventListDataParameterId": "EVENT_LIST_DATA", "EEventListData": "EVENT_LIST",
    "EFameDataParameterId": "FAME_DATA", "EFame": "FAME", "EFameGetRequestFlag": "FAME_REQUEST", "EGradeShopDataParameterId": "GRADE_SHOP_DATA", "EGradeShop": "GRADE_SHOP",
    "EWorldMapDataParameterId": "WORLD_MAP_DATA", "EBattleBookDataParameterId": "BATTLE_BOOK_DATA", "EBattleBook": "BATTLE_BOOK",
    "EChatLinkListDataParameterId": "CHAT_LINK_DATA", "EPlayRecord": "PLAY_RECORD", "EPlayRecordParameterId": "PLAY_RECORD_DATA", "EPlayTimeParamaterID": "PLAY_TIME",
    "EShopBuildCategoryID": "SHOP_BUILD", "EShopBuildParameterID": "SHOP_BUILD_PARAM", "ESkillDataParamaterId": "SKILL_DATA", "EAutoItemData": "AUTO_ITEM",
    "EAutoItemDataParamaterId": "AUTO_ITEM_DATA", "EAutoItemSlotParamaterId": "AUTO_ITEM_SLOT", "Item.EItemDataParamaterID": "ITEM_DATA", "EConfigurationParamaterID": "CONFIG",
    "EPlayerConditionID": "PLAYER_CONDITION", "EPlayerFixedStatusID": "FIXED_STATUS", "BTL_STRATEGY_KIND": "STRATEGY_KIND", "BTL_STRATEGY": "STRATEGY",
    "EPlayerSlotPage": "SLOT_PAGE", "EPlayerSlotMagicArtsID": "SLOT_ARTS", "EPlayerSlotShortcutID": "SLOT_SHORTCUT", "EAnalogId": "ANALOG",
    "EEventType": "EVENT_TYPE", "EMenuBootType": "BOOT_TYPE", "EMenuExitType": "EXIT_TYPE", "EMenuWidgetCreateFileType": "WIDGET_FILE",
    "EMenuGrowthCommandID": "GROWTH_COMMAND", "EMenuDefinitionMoveType": "MOVE_TYPE", "EMenuDefinitionFadeType": "FADE_TYPE", "EMenuGrowthNodeType": "GROWTH_NODE",
    "EMenuGrowthDisplayTargetFlag": "GROWTH_DISPLAY_FLAG", "EMenuGrowthExplainType": "GROWTH_EXPLAIN", "EMenuGrowthSystemWindowType": "GROWTH_WINDOW",
    "EMenuGrowthCameraZoomType": "GROWTH_ZOOM", "EMenuGrowthWarpCursorTargetType": "GROWTH_WARP", "EMenuGrowthSE": "GROWTH_SE", "EMenuFrameworkScriptCallbackID": "MENU_CALLBACK", "EMenuSystemScriptCallbackID": "MENU_SYSTEM_CALLBACK",
    # other scripts
    "EMenuShopType": "SHOP_TYPE", "Window.EMESSAGE_WINDOW_FLAG": "MESSAGE_WINDOW_FLAG", "Window.EMessageWindowRenderPriority": "MESSAGE_WINDOW_PRIORITY",
    "BTL_FC_FLAG": "FCHAT_FLAG", "BTL_BG_ID": "BATTLE_BG", "BTL_IF_ACTION_BUTTON_TYPE": "ACTION_BUTTON", "SCOPE_FLAG": "SCOPE_FLAG", "MAP_NPCLOOK": "NPC_LOOK",
    "ESoundEventType": "SE_EVENT", "ESoundMapChangeType": "SE_MAP_CHANGE",
}
# several enums of the game that number the same things
ITEMS = ["Tool", "Cook", "Weapon", "Guard", "Accessory", "Material", "Visual", "Value"]


def prefix(names):
    # the ends of a range are no values
    names = [n for n in names if not n.startswith(("BEGIN_", "END_", "MAX_"))] or names
    p = names[0]
    for n in names:
        while not n.startswith(p):
            p = p[:-1]
    return p[:p.rfind("_") + 1]


def main():
    text = Path(sys.argv[1]).read_text(encoding="utf-8")
    out, seen = ["# name value: constants of the scripts, made by tools/constants.py"], {}
    enums = re.findall(r"^enum (\S+)[^\n]*\n\{(.*?)^\}", text, re.S | re.M)
    items = [body for name, body in enums if name.removeprefix("EItemNo") in ITEMS]
    if len(items) != len(ITEMS):
        sys.exit("not all kinds of items")
    for m in enums + [("EItemNo", "".join(items))]:
        m = (None, *m)
        if m[1] not in ENUMS and m[1] != "EItemNo":
            continue
        values = re.findall(r"static \S+ (\w+) = (-?\d+);", m[2])
        values = [(n, int(v)) for n, v in values if n not in ("CID_NON", "PARTY_PARAMATER_ID_MAX") and not n.endswith("_DUMMY") if not n.endswith("_MAX") or n in ("BUPI_HP_MAX", "BUPI_TP_MAX", "BUPI_AC_MAX", "BUPI_CHARGE_MAX")]
        used = [n for n, _ in values if n != "MYSELF"]
        if m[1] == "ECharacterId":
            out += ["enum SELF MY ECharacterId", "MYSELF 2147483647"]
        out.append(f"enum {ENUMS.get(m[1], 'ITEM')} {prefix(used)} {m[1].split('.')[-1]}")
        taken = set()
        for n, v in values:
            if v in taken:
                continue
            taken.add(v)
            if seen.setdefault(n, v) != v:
                sys.exit(f"{n} has two values")
            out.append(f"{n} {v}")
    missing = set(ENUMS.values()) - {o.split()[1] for o in out if o.startswith("enum ")}
    if missing:
        sys.exit(f"not found: {missing}")
    path = Path(__file__).parent.parent / "hosts/xillia_constants.txt"
    path.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
    print(f"{path}: {len(seen)} constants")


main()
