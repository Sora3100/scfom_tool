struct POS {
	float value[3];
	float gain[3];
	float accel[3];
	float offset[3];
	float corners[4][4];
	float m70[2];
	int m78;
	float m7c;
	float m80;
	u32 parent;
};

struct SIZE {
	float value[3];
	float gain[3];
	float m18[3];
};

struct ROT {
	float value[3];
	float gain[3];
	float m18[9];
};

struct TEX {
	u32 id;
	u16 uv[4];
	u8 palno;
	u8 stloop;
	u8 sttime;
	u8 mf;
};

struct COL {
	float value[4][4];
	float m40[5];
};

struct MODEL {
	u32 m0;
	int obj;
	float m8[3];
};

struct STR {
	int m0;
	int addr;
	int m8;
	char mc[20];
	char m20[12];
};

struct MG1EFF {
	u8 type;
	u8 num;
	u8 alpha;
	u8 m3;
	int flag;
	u16 life;
	u16 ma;
	u16 fadein;
	u16 fadeout;
	int m10;
	int m14;
	u32 m18;
	float m1c[3];
	COL col;
	POS pos;
	float pos2[3];
	SIZE size;
	ROT rot;
	TEX tex;
	MODEL model;
	STR str;
};

struct CHARA {
	u32 id[4];
	u8 count;
	u8 m11;
	u8 m12[2];
	u8 color[14][4];
};

struct STAGE {
	u8 m0;
	float *size;
	float *m8;
};

struct ENV8C {
	u16 buttons;
	u16 m2;
};

struct ENV {
	u32 m0;
	int m4[3];
	int m10;
	u32 m14;
	u8 m18;
	u8 m19;
	u8 m1a;
	u8 m1b;
	u8 m1c;
	int m20;
	int m24;
	int m28;
	int m2c;
	STAGE stage;
	CHARA chara;
	int m88;
	ENV8C m8c;
	int m90;
	int m94;
};
