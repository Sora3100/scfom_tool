struct Vec3 {
	float x;
	float y;
	float z;
};

struct Matrix {
	float m[4][4];
};

struct Color {
	float r;
	float g;
	float b;
	float a;
};

struct ScopeEvent {
	char *name;
	int chara;
	int msg;
};

struct BattleEvent {
	int reason;
	int unitNo;
	int atLabel;
	int moLabel;
	int magicArtsID;
	int attackID;
	int attackStatus;
	int attackElement;
	int damage;
	float elementDamageRate;
	float impactPos[3];
	char bPhysical;
	char bBack;
	char bGuard;
	char bSuperGuard;
	char bCritical;
	char bGuardBreak;
	char bSuperGuardBreak;
	char bDamage;
	char bWeak;
	u8 unused_3d[3];
};

struct BattleEvent2 {
	int reason;
	int unitNo;
	int atLabel;
	int moLabel;
	int magicArtsID;
	int attackID;
	int attackStatus;
	int unknown_1c[7];
	char bPhysical;
	char bBack;
	char bGuard;
	char unknown_3b;
	char bSuperGuard;
	char bCritical;
	char bGuardBreak;
	char bSuperGuardBreak;
	char bDamage;
	char bWeak;
	u8 unused_42[2];
};

struct BootEvent {
	u32 result;
	char *text;
	int param;
};

struct LoadCompleteEvent {
	u32 result;
	char *text;
};

struct DrawEvent {
	u32 result;
};

struct SaveEvent {
	u32 result;
};

struct ChangeMapEvent {
	u32 result;
	char *name;
	char *next;
	Vec3 pos;
	float dir;
};

struct ConversationEvent {
	int target;
	char *caption;
	char *message;
	u32 result;
	char endless_lookat;
	char only_direction;
	u8 unused_12[2];
	int post_callback_arg;
};

struct AtCol {
	int atk_status;
	int atk_id;
	int col_label;
	int locator;
	float radius;
	float px;
	float py;
	float pz;
	float valid_begin_time;
	float valid_end_time;
	int timer_enable;
};

struct AttachData {
	int enable;
	int gadget_id;
	u32 transform_id;
	int is_pos_only;
};

struct KnockBack {
	int enable;
	int unit_id;
};

struct LimitedTarget {
	int enable;
	int unit_id;
};

struct Stencil {
	int kind;
	int register_kind;
	int gadget_id;
};

struct HitDeleteEarth {
	int enable;
	float offset_y;
};

struct GroupCommand {
	int effect_id;
	int kind;
	float frame;
	int refer_effect_id;
	int var_i[3];
	float var_f[3];
};

struct LinkAfterUpdate {
	int bone_id;
	Vec3 offset_pos;
	float scale;
	float alpha;
};

struct EffectUserBuffer {
	int owner_id;
	int target_id;
	int var_i[8];
	float var_f[8];
	char is_after_magic;
	u8 unused_49[3];
	int after_magic_count;
	char after_magic_possible;
	u8 unused_51[3];
	float speed;
	int color_pattern;
	float exec_frame;
	int target_party_id;
	char var_str[128];
	char after_magic_exec_admit;
	u8 unused_e5[3];
};

struct RTMapGadgetCtrl {
	int nID;
	char *szUniqName;
};

struct RTMapTerrainCtrl {
	char *szTerrainName;
	char *szTerrainFile;
	float fX;
	float fY;
	float fZ;
	int nDir;
};

struct MapBlock {
	float fX;
	float fY;
	float fZ;
	int nUniqNo;
};

struct DUN_TUN {
	u32 nFlg;
	int nRockHP[32];
	int nOreItem[16];
};

struct DUN_ARM {
	MapBlock aBlock[3];
	u32 nLiftFloor;
};

struct DUN_FNL {
	u16 nStepOnSwitchGNo;
	u16 nStepOnSwitchBNo;
};

struct DUN_CAS {
	u16 nElvStartupFloor;
	u16 unused_2;
};

struct DUN_BLOCKS {
	MapBlock aBlock[2];
};

struct DUN_FOR_PSN_MSR {
	u32 nDisableCount;
};

struct DUN_FOR {
	DUN_FOR_PSN_MSR aPoisonMushroom[8];
};

struct DUN_URS {
	u16 nStepOnSwitchGNo;
	u16 nStepOnSwitchBNo;
	u16 nGimmickFlg;
	u16 unused_6;
};

struct DUN_TUN_ORE_DATA {
	u16 nTableIndexNo;
};

struct DUN_TUN_ORE {
	u16 nSetNum;
	DUN_TUN_ORE_DATA aOreData[10];
};

struct Global {
	u32 nDummy;
	RTMapGadgetCtrl aRTMapGadgetCtrl[32];
	u32 nDUN_UND_FLG;
	DUN_TUN aDUN_TUN_001;
	DUN_TUN aDUN_TUN_002;
	DUN_ARM aDUN_ARM_010;
	DUN_ARM aDUN_ARM_011;
	DUN_ARM aDUN_ARM_012;
	DUN_ARM aDUN_ARM_013;
	DUN_ARM aDUN_ARM_014;
	DUN_ARM aDUN_ARM_015;
	DUN_ARM aDUN_ARM_016;
	DUN_ARM aDUN_ARM_017;
	RTMapTerrainCtrl aRTMapTerrainCtrl[32];
	DUN_FNL aDUN_FNL;
	DUN_CAS aDUN_CAS;
	DUN_BLOCKS aDUN_ELE_015;
	DUN_BLOCKS aDUN_ELE_018;
	DUN_BLOCKS aDUN_ELE_021;
	u32 nSUB_001_0_Wing;
	DUN_BLOCKS aDUN_HOM_013;
	DUN_BLOCKS aDUN_HOM_023;
	DUN_FOR aDUN_FOR_001;
	DUN_FOR aDUN_FOR_002;
	DUN_FOR aDUN_FOR_003;
	u32 nSUB_001_0_Wing_Total;
	DUN_URS aDUN_URS;
	u32 nShortChatOccurCount;
	int nShortChatFlg;
	DUN_TUN_ORE aDUN_TUN_001_ORE;
	DUN_TUN_ORE aDUN_TUN_002_ORE;
	char bDUN_CAS_000_MC_CTRL_SE;
	char bDUN_CAS_009_MC_CTRL_SE;
	char bDUN_CAS_010_MC_CTRL_SE;
	char bDUN_CAS_011_MC_CTRL_SE;
	char bTOW_GRG_ELV_CTRL_SE;
	char bDUN_ELE_ELV_CTRL_SE;
	char bIND_MAC_ELV_CTRL_SE;
	u8 unused_883;
	DUN_TUN aDUN_TUN_000;
	char bBattleEventWaitBoot;
	char bDUN_HOM_005_MC_CTRL_SE;
	char bDUN_HOM_011_MC_CTRL_SE;
	char bDUN_HOM_015_MC_CTRL_SE;
	char bDUN_HOM_021_MC_CTRL_SE;
	u8 unused_94d[3];
	int nDUN_TUN_DIG_ORE_NUM;
	char bDUN_ARM_ELV_CTRL_SE;
	u8 unused_955[3];
	int nFNL_HELP_ORDER[4];
	int nFNL_007_TRAP_SEED;
	int nSNO_000_ROPEWAY_ARRIVAL_SE_FLAG;
	int nSNO_002_ROPEWAY_ARRIVAL_SE_FLAG;
};

struct EncountSymbolStatusData {
	int mID;
	int mState;
	u16 mSearchDistance;
	u16 mSearchAngle;
	u16 mHeightAngle;
	u16 mEarDistance;
	u16 mActionTime;
	u16 mStopTime;
	u16 mStopTimeRandom;
	u16 mSearchSpeed;
	u16 mChaseSpeed;
	u16 mChaseSpeedRandom;
	u16 mChaseDelay;
	u16 mTerrainRadius;
	u16 mEBOffset;
};

struct EncountSymbolLayoutData {
	char *mID;
	char *mLocation;
	char *mMapID;
	Vec3 mPosition;
	u16 mSetRadius;
	u16 mDir;
	float mScale;
	u16 mChaseRange;
	u16 mChaseTime;
	u16 mPercentage;
	u16 mReviveCount;
	u16 mReviveTime;
	u16 mReviveDistance;
	int mBattleMapID;
	int mGroupIDStart;
	int mGroupIDEnd;
	u16 mEnemyMax;
	u16 mStartHigh;
	u16 mStartLow;
	u16 mEndHigh;
	u16 mEndLow;
	u16 mBitFlagNumber;
	u8 mBitFlagBool;
	u8 mOnce;
};

struct EncountSymbolBuffer {
	EncountSymbolStatusData *mStatus;
	EncountSymbolLayoutData *mLayout;
	Vec3 mStartPosition;
	char mSearchScope[16];
	char mEarScope[16];
	char mFound;
	char mEndChase;
	char mChase;
	char mStrong;
	u32 mState;
	float mChaseSpeed;
	char mUpperLevel;
	char mRunAway;
};

struct SMenuBootData {
	char *mID;
	float mWaitFrame;
	int mBootType;
};

struct SMenuExitData {
	float mWaitFrame;
	int mExitType;
	char mForce;
};

struct SMenuWidgetCreateData {
	char *mIdentifier;
	int mCreateFileType;
	char *mFileName;
	int mCustomData;
};

struct SMenuControlCreateData {
	char *mIdentifier;
	int mControlType;
	void *mArgument;
};

struct SMenuGrowthCommand {
	int mID;
	void *data;
};

struct SMenuPlaySEData {
	char *mLabel;
};

struct SMenuDefinitionMoveData {
	int mMoveType;
	Vec3 mMoveValue;
	float mMoveFrame;
};

struct SMenuDefinitionFadeData {
	int mFadeType;
	float mFadeFrame;
};

struct SPlayTime {
	u32 mHour;
	u32 mMinute;
	u32 mSecond;
	u32 mFrame;
};

struct SPlayerEquipment {
	int mWeapon;
	int mArmor;
	int mHelmet;
	int mAccessory;
};

struct SPlayerAttachment {
	int mCostume;
	int mHair;
	int mMain;
	int mSub[2];
};

struct SEventData {
	u32 mType;
	void *data;
};

struct SEventSystemCallbackFrameworkScript {
	u32 mCallType;
	char *mMenuID;
};

struct SEventInput {
	u32 mGamepadIndex;
	u32 mPress;
	u32 mRelease;
	u32 mRepeat;
	u32 mOn;
};

struct SEventDirect {
	float mFrame;
};

struct SEventFocus {
	u32 mCurrentControlID;
};

struct SEventCursor {
	u32 mWidgetID;
	u32 mControlID;
};

struct SEventGrowthMenuCollision {
	u32 mPartyID;
	u32 mNodeType;
	u32 mOrbSheet;
	u32 mNodeID;
	u32 mNodeIndex;
	float mDistance;
};

struct SEventGrowthMenuUpdateDisplay {
	u32 mTargetFlag;
};

struct SEventGrowthMenuUpdateExplain {
	u32 mType;
	char *mTitle;
	char *mMessage;
	u32 mID;
};

struct SEventGrowthMenuSystemWindow {
	u32 mType;
	char *mTitle;
	char *mMessage;
};

struct SEventGrowthMenuUpdateProfile {
	u32 mPartyID;
	u32 mOrbSheet;
	u32 mNodeID;
};

struct SEventGrowthMenuSE {
	u32 mID;
};

struct SEventGrowthRelease {
	u32 mPartyID;
	u32 mOrbSheet;
	u32 mDestinationNodeID;
};

struct SMenuGrowthCommandStartup {
	float mWaitFrame;
};

struct SMenuGrowthCommandClose {
	float mWaitFrame;
};

struct SMenuGrowthCommandRelease {
	u32 mReleaseNodeID;
};

struct SMenuGrowthCommandChangeOrbSheet {
	u32 mOrbSheet;
	float mFadeFrame;
	float mBlankFrame;
};

struct SMenuGrowthCommandChangeCharacter {
	u32 mPartyID;
	float mFadeFrame;
	float mBlankFrame;
};

struct SMenuGrowthCommandAbsorbCursor {
	int mNodeType;
	u32 mNodeID;
	float mSpeed;
	float mMinimumFrame;
	float mMaximumFrame;
};

struct SMenuGrowthCommandWarpCursor {
	u32 mCrossKeyFlag;
	int mTargetType;
	void *target;
};

struct SMenuGrowthCommandAbsorbCurrentCursor {
	float mSpeed;
	float mMinimumFrame;
	float mMaximumFrame;
};

struct SMenuGrowthCommandAutoNavigation {
	u32 mDummy;
};

struct SMenuGrowthCommandCameraZoom {
	int mType;
	char mLoop;
	float mSpeed;
	float mMinimumFrame;
	float mMaximumFrame;
};

struct SMenuControlCursorArgument {
	u32 mWidgetID;
};

struct SMenuControlListArgument {
	u32 mWidgetID;
	char *mTransformName;
};

struct SMenuControlStringArgument {
	u32 mWidgetID;
	char *mTransformName;
};

struct SMenuControlGaugeArgument {
	u32 mWidgetID;
};

struct SMenuControlScrollBarArgument {
	u32 mScrollBaseWidgetID;
	u32 mScrollBarWidgetID;
	u32 mMeasureWidgetID;
	char *mScrollBarBaseTopTransformName;
	char *mScrollBarBaseBottomTransformName;
	char *mMeasureRootTransformName;
};

struct SMenuControlHexagonArgument {
	float mAdjustIconPosition;
	float mAdjustFlowerPosition;
	float mAdjustFlowerAngle;
	Vec3 mEggPosition;
	float mEggModelAlpha;
	float mEggModelScale;
	int mEggRenderPriority;
};
