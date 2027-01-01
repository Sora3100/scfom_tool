struct CameraPoint {
	char *m_0;
	float m_4[3];
};

struct CameraData {
	char *name;
	u8 m_4;
	u8 m_5;
	char pad_6[2];
	char *target_name;
	float at[3];
	float from[3];
	float roll;
	float fov;
	float near_clip;
	float far_clip;
	float m_34;
	float m_38;
	float range_3c[2];
	float range_44[2];
	float range_4c[2];
	float range_54[2];
	float range_5c[2];
	float range_64[2];
	float m_6c;
	char pad_70[16];
	int m_80[8];
	char *m_a0;
	float m_a4;
	float m_a8[6];
	CameraPoint m_c0[4];
};

struct PosXz {
	float x;
	float z;
};

struct ArtsRequest {
	u32 arts_id;
};

struct AttackRequest {
	u32 attack_status;
	float dir_x;
	float dir_z;
	u32 is_forced;
};

struct RequestParam {
	PosXz move;
	ArtsRequest arts;
	AttackRequest attack;
	PosXz pos_xz;
	char pad_24[92];
};

struct ItemEntry {
	char *item;
	int m_4;
	int m_8;
};

struct ScenarioMessage {
	int type;
	int chara;
	char *name;
	char *text;
	char *name2;
	char *text2;
};

struct SiteName {
	char pad_0[172];
};

struct ShopData {
	char pad_0[32];
};

struct EncountArg {
	u32 flags;
	u32 encount_id;
	u32 btl_map;
	u32 event;
	u32 m_10;
	u32 formation;
	u32 encount_count;
	u32 encount_id2;
	u32 encount_id3;
	char pos[8];
	char pos2[8];
	char pos3[8];
	u32 xtm_rank;
	char *xtm_map_name;
	char pad_44[60];
};

struct GadgetArg {
	Matrix mtx;
	Color color;
	u32 flags;
	float m_54[2];
	float m_5c[2];
	float m_64[2];
	float m_6c;
	char pad_70[16];
	int params[8];
	float params_f[24];
};

struct EffectGroupCommand {
	u32 type;
	u32 m_4;
	int m_8;
	int m_c;
	int m_10;
	float m_14;
};

struct NumberData {
	char *text;
	int max;
	int min;
	int value;
	u32 flags;
};

struct SearchPoint {
	int id;
	char pad_4[12];
	int m_10;
	char pad_14[12];
	float m_20;
	char pad_24[4];
};

struct SearchPointPos {
	int progress_from;
	int progress_to;
	int map_name;
	char m_c[16];
	int x;
	int y;
	int z;
	int dir;
	int radius;
};

struct CreateRequest {
	int chara;
	u32 m_4;
	u32 m_8;
	int m_c;
	Vec3 pos;
	Vec3 rot;
	Vec3 scale;
	float m_34;
	u8 m_38;
	u8 m_39;
	char pad_3a[198];
};

struct WindowItem {
	int item;
	int count;
	char *text;
	float m_c;
};

struct ArtsRate {
	int arts_id;
	int hp_percent;
	int rate;
};

struct TreasureBox {
	int m_0;
	u32 progress_from;
	u32 progress_to;
	int m_c;
	u32 m_10;
	int m_14;
	int m_18;
	int m_1c;
	int m_20;
	int m_24;
	u32 m_28;
	u32 m_2c;
	u32 m_30;
	int m_34;
	char pad_38[8];
};

struct TreasureItem {
	int item;
	int count;
};

struct ItemList {
	int item;
};
