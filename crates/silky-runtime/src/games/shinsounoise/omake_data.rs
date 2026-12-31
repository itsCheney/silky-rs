//! Tables of シンソウノイズ ～受信探偵の事件簿～'s extras, read from the
//! executable: the CG groups (`CCGMode`), their layers, and the music room's
//! tracks (`CMusicMode`).

/// A CG of the gallery: its seen bit index and the pictures that make it
/// (the first is drawn first, the rest over it).
pub struct CgEntry {
    pub index: u16,
    pub layers: &'static [&'static str],
}

/// A cell of the CG mode: the sheet of its thumbnails and its CGs.
pub struct CgGroup {
    pub akb: &'static str,
    pub entries: &'static [CgEntry],
}

/// The seven pages of twelve cells (the last page has eight).
pub static CG_GROUPS: &[CgGroup] = &[
    CgGroup {
        akb: "cg_ev0100.akb",
        entries: &[
            CgEntry {
                index: 0,
                layers: &["ev0100.akb", "ev0100_h23.akb"],
            },
            CgEntry {
                index: 1,
                layers: &["ev0115.akb"],
            },
            CgEntry {
                index: 2,
                layers: &["ev0116.akb"],
            },
            CgEntry {
                index: 3,
                layers: &["ev0119.akb"],
            },
            CgEntry {
                index: 4,
                layers: &["ev0118.akb"],
            },
            CgEntry {
                index: 5,
                layers: &["ev0107.akb"],
            },
            CgEntry {
                index: 6,
                layers: &["ev0113.akb"],
            },
            CgEntry {
                index: 7,
                layers: &["ev0103.akb"],
            },
            CgEntry {
                index: 8,
                layers: &["ev0106.akb"],
            },
            CgEntry {
                index: 9,
                layers: &["ev0100.akb", "ev0100_h31.akb"],
            },
            CgEntry {
                index: 10,
                layers: &[
                    "ev0100.akb",
                    "ev0100_h31.akb",
                    "ev0100_h02.akb",
                    "ev0100_h12.akb",
                    "ev0100_h42.akb",
                    "ev0100_h23.akb",
                ],
            },
            CgEntry {
                index: 11,
                layers: &[
                    "ev0100.akb",
                    "ev0100_h32.akb",
                    "ev0100_h02.akb",
                    "ev0100_h12.akb",
                    "ev0100_h42.akb",
                    "ev0100_h23.akb",
                ],
            },
            CgEntry {
                index: 12,
                layers: &["ev0104.akb"],
            },
            CgEntry {
                index: 13,
                layers: &["ev0108.akb"],
            },
            CgEntry {
                index: 14,
                layers: &["ev0109.akb"],
            },
            CgEntry {
                index: 15,
                layers: &["ev0100.akb"],
            },
            CgEntry {
                index: 16,
                layers: &["ev0105.akb"],
            },
            CgEntry {
                index: 17,
                layers: &[
                    "ev0100.akb",
                    "ev0100_h31.akb",
                    "ev0100_h01.akb",
                    "ev0100_h11.akb",
                    "ev0100_h41.akb",
                    "ev0100_h23.akb",
                ],
            },
            CgEntry {
                index: 18,
                layers: &["ev0101.akb"],
            },
            CgEntry {
                index: 19,
                layers: &["ev0110.akb"],
            },
            CgEntry {
                index: 20,
                layers: &["ev0112.akb"],
            },
            CgEntry {
                index: 21,
                layers: &["ev0100.akb", "ev0100_h02.akb"],
            },
            CgEntry {
                index: 22,
                layers: &["ev0102.akb"],
            },
            CgEntry {
                index: 23,
                layers: &["ev0114.akb"],
            },
            CgEntry {
                index: 24,
                layers: &["ev0100.akb", "ev0100_h23.akb", "ev0100_h01.akb"],
            },
            CgEntry {
                index: 25,
                layers: &[
                    "ev0100.akb",
                    "ev0100_h01.akb",
                    "ev0100_h11.akb",
                    "ev0100_h41.akb",
                    "ev0100_h23.akb",
                ],
            },
            CgEntry {
                index: 26,
                layers: &[
                    "ev0100.akb",
                    "ev0100_h01.akb",
                    "ev0100_h11.akb",
                    "ev0100_h23.akb",
                ],
            },
            CgEntry {
                index: 27,
                layers: &[
                    "ev0100.akb",
                    "ev0100_h32.akb",
                    "ev0100_h02.akb",
                    "ev0100_h12.akb",
                    "ev0100_h42.akb",
                ],
            },
            CgEntry {
                index: 28,
                layers: &["ev0120.akb"],
            },
            CgEntry {
                index: 29,
                layers: &["ev0121.akb"],
            },
            CgEntry {
                index: 30,
                layers: &["ev0122.akb"],
            },
            CgEntry {
                index: 31,
                layers: &["ev0123.akb"],
            },
            CgEntry {
                index: 32,
                layers: &["ev0130.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0200.akb",
        entries: &[
            CgEntry {
                index: 33,
                layers: &["ev0200.akb"],
            },
            CgEntry {
                index: 34,
                layers: &["ev0202.akb"],
            },
            CgEntry {
                index: 35,
                layers: &["ev0201.akb"],
            },
            CgEntry {
                index: 36,
                layers: &["ev0201.akb", "ev0201_h02.akb"],
            },
            CgEntry {
                index: 37,
                layers: &["ev0201.akb", "ev0201_h03.akb"],
            },
            CgEntry {
                index: 38,
                layers: &["ev0201.akb", "ev0201_h04.akb"],
            },
            CgEntry {
                index: 39,
                layers: &["ev0201.akb", "ev0201_h05.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0901.akb",
        entries: &[
            CgEntry {
                index: 40,
                layers: &["ev0901.akb"],
            },
            CgEntry {
                index: 41,
                layers: &["ev0902.akb"],
            },
            CgEntry {
                index: 42,
                layers: &["ev0900.akb"],
            },
            CgEntry {
                index: 43,
                layers: &["ev0904.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0300.akb",
        entries: &[
            CgEntry {
                index: 44,
                layers: &["ev0300.akb"],
            },
            CgEntry {
                index: 45,
                layers: &["ev0300.akb", "ev0300_h02.akb"],
            },
            CgEntry {
                index: 46,
                layers: &["ev0300.akb", "ev0300_h03.akb"],
            },
            CgEntry {
                index: 47,
                layers: &["ev0300.akb", "ev0300_h04.akb"],
            },
            CgEntry {
                index: 48,
                layers: &["ev0300.akb", "ev0300_h05.akb"],
            },
            CgEntry {
                index: 49,
                layers: &["ev0300.akb", "ev0300_h06.akb"],
            },
            CgEntry {
                index: 50,
                layers: &["ev0301.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0400.akb",
        entries: &[
            CgEntry {
                index: 51,
                layers: &["ev0400.akb"],
            },
            CgEntry {
                index: 52,
                layers: &["ev0401.akb", "ev0400_h02.akb"],
            },
            CgEntry {
                index: 53,
                layers: &["ev0402.akb", "ev0400_h03.akb"],
            },
            CgEntry {
                index: 54,
                layers: &["ev0402.akb", "ev0400_h02.akb"],
            },
            CgEntry {
                index: 55,
                layers: &["ev0402.akb", "ev0400_h04.akb"],
            },
            CgEntry {
                index: 56,
                layers: &["ev0402.akb", "ev0400_h05.akb"],
            },
            CgEntry {
                index: 57,
                layers: &["ev0403.akb", "ev0400_h02.akb"],
            },
            CgEntry {
                index: 58,
                layers: &["ev0404.akb", "ev0400_h03.akb"],
            },
            CgEntry {
                index: 59,
                layers: &["ev0404.akb", "ev0400_h05.akb"],
            },
            CgEntry {
                index: 60,
                layers: &["ev0404.akb", "ev0400_h02.akb"],
            },
            CgEntry {
                index: 61,
                layers: &["ev0404.akb", "ev0400_h04.akb"],
            },
            CgEntry {
                index: 62,
                layers: &["ev0404.akb", "ev0400_h06.akb"],
            },
            CgEntry {
                index: 63,
                layers: &["ev0404.akb"],
            },
            CgEntry {
                index: 64,
                layers: &["ev0405.akb", "ev0400_h06.akb"],
            },
            CgEntry {
                index: 65,
                layers: &["ev0405.akb", "ev0400_h05.akb"],
            },
            CgEntry {
                index: 66,
                layers: &["ev0405.akb", "ev0400_h04.akb"],
            },
            CgEntry {
                index: 67,
                layers: &["ev0405.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0500.akb",
        entries: &[
            CgEntry {
                index: 68,
                layers: &["ev0500.akb"],
            },
            CgEntry {
                index: 69,
                layers: &["ev0501.akb", "ev0500_h01.akb"],
            },
            CgEntry {
                index: 70,
                layers: &["ev0502.akb"],
            },
            CgEntry {
                index: 71,
                layers: &["ev0502.akb", "ev0500_h02.akb"],
            },
            CgEntry {
                index: 72,
                layers: &["ev0502.akb", "ev0500_h01.akb"],
            },
            CgEntry {
                index: 73,
                layers: &["ev0502.akb", "ev0500_h03.akb"],
            },
            CgEntry {
                index: 74,
                layers: &["ev0503.akb", "ev0500_h02.akb"],
            },
            CgEntry {
                index: 75,
                layers: &["ev0503.akb", "ev0500_h04.akb"],
            },
            CgEntry {
                index: 76,
                layers: &["ev0503.akb"],
            },
            CgEntry {
                index: 77,
                layers: &["ev0503.akb", "ev0500_h01.akb"],
            },
            CgEntry {
                index: 78,
                layers: &["ev0503.akb", "ev0500_h05.akb"],
            },
            CgEntry {
                index: 79,
                layers: &["ev0503.akb", "ev0500_h06.akb"],
            },
            CgEntry {
                index: 80,
                layers: &["ev0503.akb", "ev0500_h07.akb"],
            },
            CgEntry {
                index: 81,
                layers: &["ev0503.akb", "ev0500_h08.akb"],
            },
            CgEntry {
                index: 82,
                layers: &["ev0503.akb", "ev0500_h09.akb"],
            },
            CgEntry {
                index: 83,
                layers: &["ev0504.akb", "ev0500_h09.akb"],
            },
            CgEntry {
                index: 84,
                layers: &["ev0504.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0600.akb",
        entries: &[
            CgEntry {
                index: 85,
                layers: &["ev0600.akb"],
            },
            CgEntry {
                index: 86,
                layers: &["ev0600.akb", "ev0600_h04.akb"],
            },
            CgEntry {
                index: 87,
                layers: &["ev0600.akb", "ev0600_h01.akb"],
            },
            CgEntry {
                index: 88,
                layers: &["ev0600.akb", "ev0600_h03.akb"],
            },
            CgEntry {
                index: 89,
                layers: &["ev0600.akb", "ev0600_h02.akb"],
            },
            CgEntry {
                index: 90,
                layers: &["ev0601.akb", "ev0600_h02.akb", "ev0605.akb"],
            },
            CgEntry {
                index: 91,
                layers: &["ev0601.akb", "ev0600_h05.akb", "ev0602.akb"],
            },
            CgEntry {
                index: 92,
                layers: &["ev0601.akb", "ev0600_h05.akb", "ev0603.akb"],
            },
            CgEntry {
                index: 93,
                layers: &["ev0601.akb", "ev0600_h04.akb", "ev0603.akb"],
            },
            CgEntry {
                index: 94,
                layers: &["ev0601.akb", "ev0600_h06.akb", "ev0603.akb"],
            },
            CgEntry {
                index: 95,
                layers: &["ev0601.akb", "ev0600_h02.akb"],
            },
            CgEntry {
                index: 96,
                layers: &["ev0601.akb", "ev0600_h02.akb", "ev0604.akb"],
            },
            CgEntry {
                index: 97,
                layers: &["ev0601.akb", "ev0600_h02.akb", "ev0604.akb", "ev06_ho1.akb"],
            },
            CgEntry {
                index: 98,
                layers: &["ev0601.akb", "ev0600_h04.akb", "ev0604.akb", "ev06_ho1.akb"],
            },
            CgEntry {
                index: 99,
                layers: &["ev0601.akb", "ev0600_h06.akb", "ev0604.akb", "ev06_ho1.akb"],
            },
            CgEntry {
                index: 100,
                layers: &["ev0601.akb", "ev0600_h07.akb", "ev0604.akb", "ev06_ho1.akb"],
            },
            CgEntry {
                index: 101,
                layers: &["ev0601.akb", "ev0600_h06.akb"],
            },
            CgEntry {
                index: 102,
                layers: &["ev0606.akb"],
            },
            CgEntry {
                index: 103,
                layers: &["ev0607.akb"],
            },
            CgEntry {
                index: 104,
                layers: &["ev0608.akb"],
            },
            CgEntry {
                index: 105,
                layers: &["ev0609.akb"],
            },
            CgEntry {
                index: 106,
                layers: &["ev0610.akb"],
            },
            CgEntry {
                index: 107,
                layers: &["ev0611.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1400.akb",
        entries: &[
            CgEntry {
                index: 784,
                layers: &["bg9800.akb", "ev1400.akb"],
            },
            CgEntry {
                index: 785,
                layers: &["bg9800.akb", "ev1401.akb"],
            },
            CgEntry {
                index: 787,
                layers: &["bg9800.akb", "ev1403.akb"],
            },
            CgEntry {
                index: 786,
                layers: &["bg9800.akb", "ev1402.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0800.akb",
        entries: &[
            CgEntry {
                index: 108,
                layers: &["ev0800.akb"],
            },
            CgEntry {
                index: 109,
                layers: &["ev0800.akb", "ev0800_h01.akb"],
            },
            CgEntry {
                index: 110,
                layers: &["ev0801.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev0700.akb",
        entries: &[
            CgEntry {
                index: 111,
                layers: &["ev0700.akb"],
            },
            CgEntry {
                index: 112,
                layers: &["ev0700.akb", "ev0700_h12.akb"],
            },
            CgEntry {
                index: 113,
                layers: &["ev0700.akb", "ev0700_h03.akb", "ev0700_h12.akb"],
            },
            CgEntry {
                index: 114,
                layers: &["ev0700.akb", "ev0700_h06.akb", "ev0700_h11.akb"],
            },
            CgEntry {
                index: 115,
                layers: &["ev0700.akb", "ev0700_h03.akb"],
            },
            CgEntry {
                index: 116,
                layers: &["ev0700.akb", "ev0700_h02.akb", "ev0700_h12.akb"],
            },
            CgEntry {
                index: 117,
                layers: &["ev0700.akb", "ev0700_h02.akb"],
            },
            CgEntry {
                index: 118,
                layers: &["ev0700.akb", "ev0700_h02.akb", "ev0700_h11.akb"],
            },
            CgEntry {
                index: 119,
                layers: &["ev0700.akb", "ev0700_h05.akb", "ev0700_h11.akb"],
            },
            CgEntry {
                index: 120,
                layers: &["ev0700.akb", "ev0700_h11.akb"],
            },
            CgEntry {
                index: 121,
                layers: &["ev0700.akb", "ev0700_h03.akb", "ev0700_h11.akb"],
            },
            CgEntry {
                index: 122,
                layers: &["ev0701.akb"],
            },
            CgEntry {
                index: 123,
                layers: &["ev0701.akb", "ev0700_h06.akb"],
            },
            CgEntry {
                index: 124,
                layers: &["ev0701.akb", "ev0700_h04.akb"],
            },
            CgEntry {
                index: 125,
                layers: &["ev0701.akb", "ev0700_h05.akb"],
            },
            CgEntry {
                index: 126,
                layers: &["ev0702.akb"],
            },
            CgEntry {
                index: 127,
                layers: &["ev0702.akb", "ev0700_h06.akb"],
            },
            CgEntry {
                index: 128,
                layers: &["ev0702.akb", "ev0700_h05.akb"],
            },
            CgEntry {
                index: 129,
                layers: &["ev0702.akb", "ev0700_h04.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1201.akb",
        entries: &[
            CgEntry {
                index: 130,
                layers: &["ev1201.akb"],
            },
            CgEntry {
                index: 131,
                layers: &["ev1201.akb", "ev1200_h13.akb"],
            },
            CgEntry {
                index: 132,
                layers: &["ev1200.akb"],
            },
            CgEntry {
                index: 133,
                layers: &["ev1200.akb", "ev1200_h01.akb"],
            },
            CgEntry {
                index: 134,
                layers: &["ev1200.akb", "ev1200_h04.akb", "ev1200_h11.akb"],
            },
            CgEntry {
                index: 135,
                layers: &["ev1200.akb", "ev1200_h12.akb"],
            },
            CgEntry {
                index: 136,
                layers: &["ev1200.akb", "ev1200_h01.akb", "ev1200_h12.akb"],
            },
            CgEntry {
                index: 137,
                layers: &["ev1200.akb", "ev1200_h02.akb", "ev1200_h12.akb"],
            },
            CgEntry {
                index: 138,
                layers: &["ev1200.akb", "ev1200_h04.akb", "ev1200_h12.akb"],
            },
            CgEntry {
                index: 139,
                layers: &["ev1200.akb", "ev1200_h03.akb", "ev1200_h12.akb"],
            },
            CgEntry {
                index: 140,
                layers: &["ev1200.akb", "ev1200_h04.akb"],
            },
            CgEntry {
                index: 141,
                layers: &["ev1200.akb", "ev1200_h05.akb", "ev1200_h12.akb"],
            },
            CgEntry {
                index: 142,
                layers: &["ev1200.akb", "ev1200_h05.akb"],
            },
            CgEntry {
                index: 143,
                layers: &["ev1200.akb", "ev1200_h05.akb", "ev1200_h13.akb"],
            },
            CgEntry {
                index: 144,
                layers: &[
                    "ev1200.akb",
                    "ev1200_h02.akb",
                    "ev1200_h12.akb",
                    "ev1200_ho.akb",
                ],
            },
            CgEntry {
                index: 145,
                layers: &["ev1200.akb", "ev1200_h12.akb", "ev1200_ho.akb"],
            },
            CgEntry {
                index: 146,
                layers: &["ev1200.akb", "ev1200_h02.akb", "ev1200_ho.akb"],
            },
            CgEntry {
                index: 147,
                layers: &["ev1200.akb", "ev1200_h13.akb"],
            },
            CgEntry {
                index: 148,
                layers: &["ev1202.akb"],
            },
            CgEntry {
                index: 149,
                layers: &["ev1200.akb", "ev1200_h03.akb"],
            },
            CgEntry {
                index: 150,
                layers: &["ev1200.akb", "ev1200_h03.akb", "ev1200_h11.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1000.akb",
        entries: &[
            CgEntry {
                index: 151,
                layers: &["ev1000.akb"],
            },
            CgEntry {
                index: 152,
                layers: &["ev1001.akb", "ev1000_h01.akb"],
            },
            CgEntry {
                index: 153,
                layers: &["ev1001.akb", "ev1000_h02.akb"],
            },
            CgEntry {
                index: 154,
                layers: &["ev1001.akb", "ev1000_h03.akb"],
            },
            CgEntry {
                index: 155,
                layers: &["ev1002.akb", "ev1000_h02.akb"],
            },
            CgEntry {
                index: 156,
                layers: &["ev1002.akb", "ev1000_h01.akb"],
            },
            CgEntry {
                index: 157,
                layers: &["ev1002.akb", "ev1000_h03.akb"],
            },
            CgEntry {
                index: 158,
                layers: &["ev1003.akb", "ev1000_h02.akb"],
            },
            CgEntry {
                index: 159,
                layers: &["ev1003.akb", "ev1000_h01.akb"],
            },
            CgEntry {
                index: 160,
                layers: &["ev1003.akb", "ev1000_h03.akb"],
            },
            CgEntry {
                index: 161,
                layers: &["ev1003.akb", "ev1000_h04.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1100.akb",
        entries: &[
            CgEntry {
                index: 162,
                layers: &["ev1100.akb"],
            },
            CgEntry {
                index: 163,
                layers: &["ev1100.akb", "ev1100_h01.akb"],
            },
            CgEntry {
                index: 164,
                layers: &["ev1101.akb"],
            },
            CgEntry {
                index: 165,
                layers: &["ev1101.akb", "ev1100_h02.akb"],
            },
            CgEntry {
                index: 166,
                layers: &["ev1102.akb"],
            },
            CgEntry {
                index: 167,
                layers: &["ev1102.akb", "ev1100_h02.akb"],
            },
            CgEntry {
                index: 168,
                layers: &["ev1103.akb", "ev1100_h02.akb"],
            },
            CgEntry {
                index: 169,
                layers: &["ev1103.akb", "ev1100_h01.akb"],
            },
            CgEntry {
                index: 170,
                layers: &["ev1103.akb", "ev1100_h03.akb"],
            },
            CgEntry {
                index: 171,
                layers: &["ev1103.akb", "ev1100_h04.akb"],
            },
            CgEntry {
                index: 172,
                layers: &["ev1101.akb", "ev1100_h03.akb"],
            },
            CgEntry {
                index: 173,
                layers: &["ev1104.akb", "ev1100_h01.akb"],
            },
            CgEntry {
                index: 174,
                layers: &["ev1104.akb"],
            },
            CgEntry {
                index: 175,
                layers: &["ev1104.akb", "ev1100_h03.akb"],
            },
            CgEntry {
                index: 176,
                layers: &["ev1105.akb", "ev1100_h02.akb"],
            },
            CgEntry {
                index: 177,
                layers: &["ev1105.akb", "ev1100_h01.akb"],
            },
            CgEntry {
                index: 178,
                layers: &["ev1109.akb", "ev1100_h03.akb"],
            },
            CgEntry {
                index: 179,
                layers: &["ev1109.akb", "ev1100_h01.akb"],
            },
            CgEntry {
                index: 180,
                layers: &["ev1109.akb", "ev1100_h02.akb"],
            },
            CgEntry {
                index: 181,
                layers: &["ev1106.akb", "ev1100_h02.akb"],
            },
            CgEntry {
                index: 182,
                layers: &["ev1106.akb", "ev1100_h01.akb"],
            },
            CgEntry {
                index: 183,
                layers: &["ev1106.akb", "ev1100_h03.akb"],
            },
            CgEntry {
                index: 184,
                layers: &["ev1106.akb", "ev1100_h04.akb"],
            },
            CgEntry {
                index: 185,
                layers: &["ev1107.akb", "ev1100_h03.akb"],
            },
            CgEntry {
                index: 186,
                layers: &["ev1108.akb", "ev1100_h01.akb"],
            },
            CgEntry {
                index: 187,
                layers: &["ev1108.akb", "ev1100_h03.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1300_a.akb",
        entries: &[
            CgEntry {
                index: 188,
                layers: &["ev1300.akb"],
            },
            CgEntry {
                index: 189,
                layers: &["ev1301.akb"],
            },
            CgEntry {
                index: 190,
                layers: &["ev1302.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1501.akb",
        entries: &[
            CgEntry {
                index: 191,
                layers: &["ev1501.akb"],
            },
            CgEntry {
                index: 192,
                layers: &["ev1501.akb", "ev1500_h02.akb"],
            },
            CgEntry {
                index: 193,
                layers: &["ev1501.akb", "ev1500_h12.akb"],
            },
            CgEntry {
                index: 194,
                layers: &["ev1502.akb"],
            },
            CgEntry {
                index: 195,
                layers: &[
                    "ev1500.akb",
                    "ev1500_h02.akb",
                    "ev1500_h12.akb",
                    "ev1500_h22.akb",
                ],
            },
            CgEntry {
                index: 196,
                layers: &[
                    "ev1500.akb",
                    "ev1500_h03.akb",
                    "ev1500_h12.akb",
                    "ev1500_h22.akb",
                ],
            },
            CgEntry {
                index: 197,
                layers: &[
                    "ev1500.akb",
                    "ev1500_h03.akb",
                    "ev1500_h13.akb",
                    "ev1500_h23.akb",
                    "ev1500_h32.akb",
                ],
            },
            CgEntry {
                index: 198,
                layers: &[
                    "ev1500.akb",
                    "ev1500_h04.akb",
                    "ev1500_h14.akb",
                    "ev1500_h24.akb",
                    "ev1500_h33.akb",
                ],
            },
            CgEntry {
                index: 199,
                layers: &["ev1503.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1600.akb",
        entries: &[
            CgEntry {
                index: 200,
                layers: &["ev1600.akb"],
            },
            CgEntry {
                index: 201,
                layers: &["ev1600.akb", "ev1600_h01.akb"],
            },
            CgEntry {
                index: 202,
                layers: &["ev1600.akb", "ev1600_h01.akb", "ev1601_h01.akb"],
            },
            CgEntry {
                index: 203,
                layers: &["ev1600.akb", "ev1600_h02.akb", "ev1601_h02.akb"],
            },
            CgEntry {
                index: 204,
                layers: &["ev1600.akb", "ev1600_h01.akb", "ev1601_h02.akb"],
            },
            CgEntry {
                index: 205,
                layers: &["ev1600.akb", "ev1601_h02.akb"],
            },
            CgEntry {
                index: 206,
                layers: &["ev1600.akb", "ev1601_h01.akb"],
            },
            CgEntry {
                index: 207,
                layers: &["ev1601.akb", "ev1601_h02.akb"],
            },
            CgEntry {
                index: 208,
                layers: &["ev1601.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1700.akb",
        entries: &[
            CgEntry {
                index: 209,
                layers: &["ev1700.akb"],
            },
            CgEntry {
                index: 210,
                layers: &["ev1700.akb", "ev1700_h01.akb"],
            },
            CgEntry {
                index: 211,
                layers: &["ev1700.akb", "ev1700_h02.akb"],
            },
            CgEntry {
                index: 212,
                layers: &["ev1700.akb", "ev1700_h03.akb"],
            },
            CgEntry {
                index: 213,
                layers: &["ev1700.akb", "ev1700_h04.akb"],
            },
            CgEntry {
                index: 214,
                layers: &["ev1700.akb", "ev1700_h05.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1800.akb",
        entries: &[
            CgEntry {
                index: 215,
                layers: &["ev1800.akb"],
            },
            CgEntry {
                index: 216,
                layers: &["ev1800.akb", "ev1800_h01.akb"],
            },
            CgEntry {
                index: 217,
                layers: &["ev1800.akb", "ev1800_h02.akb"],
            },
            CgEntry {
                index: 218,
                layers: &["ev1800.akb", "ev1800_h03.akb"],
            },
            CgEntry {
                index: 219,
                layers: &["ev1800.akb", "ev1800_h04.akb"],
            },
            CgEntry {
                index: 220,
                layers: &["ev1800.akb", "ev1800_h05.akb"],
            },
            CgEntry {
                index: 221,
                layers: &["ev1801.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev1900.akb",
        entries: &[
            CgEntry {
                index: 222,
                layers: &["ev1900.akb"],
            },
            CgEntry {
                index: 223,
                layers: &["ev1900.akb", "ev1900_h01.akb"],
            },
            CgEntry {
                index: 224,
                layers: &["ev1901.akb", "ev1900_h02.akb"],
            },
            CgEntry {
                index: 225,
                layers: &["ev1901.akb", "ev1900_h01.akb"],
            },
            CgEntry {
                index: 226,
                layers: &["ev1902.akb", "ev1900_h03.akb"],
            },
            CgEntry {
                index: 227,
                layers: &["ev1902.akb", "ev1900_h01.akb"],
            },
            CgEntry {
                index: 228,
                layers: &["ev1902.akb", "ev1900_h02.akb"],
            },
            CgEntry {
                index: 229,
                layers: &["ev1902.akb", "ev1900_h04.akb"],
            },
            CgEntry {
                index: 230,
                layers: &["ev1903.akb", "ev1900_h01.akb"],
            },
            CgEntry {
                index: 231,
                layers: &["ev1903.akb", "ev1900_h05.akb"],
            },
            CgEntry {
                index: 232,
                layers: &["ev1904.akb", "ev1900_h04.akb"],
            },
            CgEntry {
                index: 233,
                layers: &["ev1904.akb", "ev1900_h01.akb"],
            },
            CgEntry {
                index: 234,
                layers: &["ev1905.akb", "ev1900_h02.akb"],
            },
            CgEntry {
                index: 235,
                layers: &["ev1905.akb", "ev1900_h01.akb"],
            },
            CgEntry {
                index: 236,
                layers: &["ev1905.akb", "ev1900_h03.akb"],
            },
            CgEntry {
                index: 237,
                layers: &["ev1905.akb", "ev1900_h05.akb"],
            },
            CgEntry {
                index: 238,
                layers: &["ev1903.akb", "ev1900_h06.akb"],
            },
            CgEntry {
                index: 239,
                layers: &["ev1903.akb", "ev1900_h03.akb"],
            },
            CgEntry {
                index: 240,
                layers: &["ev1903.akb", "ev1900_h04.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2005.akb",
        entries: &[
            CgEntry {
                index: 241,
                layers: &["ev2005.akb"],
            },
            CgEntry {
                index: 242,
                layers: &["ev2000.akb", "ev2000_h02.akb"],
            },
            CgEntry {
                index: 243,
                layers: &["ev2000.akb", "ev2000_h03.akb"],
            },
            CgEntry {
                index: 244,
                layers: &["ev2009.akb", "ev2000_h02.akb"],
            },
            CgEntry {
                index: 245,
                layers: &["ev2009.akb"],
            },
            CgEntry {
                index: 246,
                layers: &["ev2010.akb", "ev2000_h02.akb"],
            },
            CgEntry {
                index: 247,
                layers: &["ev2001.akb", "ev2000_h02.akb"],
            },
            CgEntry {
                index: 248,
                layers: &["ev2001.akb", "ev2000_h03.akb"],
            },
            CgEntry {
                index: 249,
                layers: &["ev2001.akb", "ev2000_h04.akb"],
            },
            CgEntry {
                index: 250,
                layers: &["ev2002.akb", "ev2000_h03.akb"],
            },
            CgEntry {
                index: 251,
                layers: &["ev2002.akb", "ev2000_h02.akb"],
            },
            CgEntry {
                index: 252,
                layers: &["ev2007.akb", "ev2000_h06.akb"],
            },
            CgEntry {
                index: 253,
                layers: &["ev2007.akb", "ev2000_h01.akb"],
            },
            CgEntry {
                index: 254,
                layers: &["ev2001.akb", "ev2000_h05.akb"],
            },
            CgEntry {
                index: 255,
                layers: &["ev2008.akb", "ev2000_h05.akb"],
            },
            CgEntry {
                index: 256,
                layers: &["ev2003.akb", "ev2000_h06.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2100.akb",
        entries: &[
            CgEntry {
                index: 793,
                layers: &["bg2400.akb", "ev2102.akb"],
            },
            CgEntry {
                index: 792,
                layers: &["bg2400.akb", "ev2101.akb"],
            },
            CgEntry {
                index: 794,
                layers: &["bg2400.akb", "ev2103.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2201.akb",
        entries: &[
            CgEntry {
                index: 257,
                layers: &["ev2201.akb"],
            },
            CgEntry {
                index: 259,
                layers: &["ev2201.akb", "ev2200_h01.akb"],
            },
            CgEntry {
                index: 258,
                layers: &["ev2200.akb", "ev2200_h01.akb"],
            },
            CgEntry {
                index: 260,
                layers: &["ev2200.akb", "ev2200_h02.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2700.akb",
        entries: &[
            CgEntry {
                index: 261,
                layers: &["ev2700.akb"],
            },
            CgEntry {
                index: 262,
                layers: &["ev2701.akb"],
            },
            CgEntry {
                index: 263,
                layers: &["ev2702.akb"],
            },
            CgEntry {
                index: 264,
                layers: &["ev2703.akb"],
            },
            CgEntry {
                index: 265,
                layers: &["ev2704.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2301.akb",
        entries: &[
            CgEntry {
                index: 266,
                layers: &["ev2301.akb", "ev2300_h01.akb"],
            },
            CgEntry {
                index: 267,
                layers: &["ev2300.akb", "ev2300_h02.akb"],
            },
            CgEntry {
                index: 268,
                layers: &["ev2300.akb", "ev2300_h03.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2400.akb",
        entries: &[
            CgEntry {
                index: 269,
                layers: &["ev2400.akb"],
            },
            CgEntry {
                index: 270,
                layers: &["ev2400.akb", "ev2400_h01.akb"],
            },
            CgEntry {
                index: 271,
                layers: &["ev2400.akb", "ev2400_h02.akb"],
            },
            CgEntry {
                index: 272,
                layers: &["ev2400.akb", "ev2400_h04.akb"],
            },
            CgEntry {
                index: 273,
                layers: &["ev2400.akb", "ev2400_h03.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2500.akb",
        entries: &[
            CgEntry {
                index: 274,
                layers: &["ev2500.akb"],
            },
            CgEntry {
                index: 275,
                layers: &["ev2500.akb", "ev2500_h02.akb"],
            },
            CgEntry {
                index: 276,
                layers: &["ev2500.akb", "ev2500_h03.akb"],
            },
            CgEntry {
                index: 277,
                layers: &["ev2501.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3000.akb",
        entries: &[
            CgEntry {
                index: 278,
                layers: &["ev3000.akb"],
            },
            CgEntry {
                index: 279,
                layers: &["ev3000.akb", "ev3000_h01.akb"],
            },
            CgEntry {
                index: 280,
                layers: &["ev3000.akb", "ev3000_h02.akb"],
            },
            CgEntry {
                index: 281,
                layers: &["ev3001.akb"],
            },
            CgEntry {
                index: 282,
                layers: &["ev3002.akb"],
            },
            CgEntry {
                index: 283,
                layers: &["ev3003.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3100.akb",
        entries: &[
            CgEntry {
                index: 284,
                layers: &["ev3100.akb"],
            },
            CgEntry {
                index: 285,
                layers: &["ev3101.akb", "ev3100_h01.akb"],
            },
            CgEntry {
                index: 286,
                layers: &["ev3105.akb", "ev3100_h01.akb"],
            },
            CgEntry {
                index: 287,
                layers: &["ev3105.akb", "ev3100_h02.akb"],
            },
            CgEntry {
                index: 288,
                layers: &["ev3105.akb", "ev3100_h03.akb"],
            },
            CgEntry {
                index: 289,
                layers: &["ev3105.akb", "ev3100_h04.akb"],
            },
            CgEntry {
                index: 290,
                layers: &["ev3103.akb", "ev3100_h05.akb"],
            },
            CgEntry {
                index: 291,
                layers: &["ev3103.akb", "ev3100_h06.akb"],
            },
            CgEntry {
                index: 292,
                layers: &["ev3102.akb"],
            },
            CgEntry {
                index: 293,
                layers: &["ev3102.akb", "ev3100_h04.akb"],
            },
            CgEntry {
                index: 294,
                layers: &["ev3102.akb", "ev3100_h07.akb"],
            },
            CgEntry {
                index: 295,
                layers: &["ev3106.akb", "ev3100_h07.akb"],
            },
            CgEntry {
                index: 296,
                layers: &["ev3107.akb", "ev3100_h07.akb"],
            },
            CgEntry {
                index: 297,
                layers: &["ev3104.akb", "ev3100_h02.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2600.akb",
        entries: &[
            CgEntry {
                index: 298,
                layers: &["ev2600.akb"],
            },
            CgEntry {
                index: 299,
                layers: &["ev2601.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3500.akb",
        entries: &[
            CgEntry {
                index: 300,
                layers: &["ev3500.akb"],
            },
            CgEntry {
                index: 301,
                layers: &["ev3501.akb"],
            },
            CgEntry {
                index: 302,
                layers: &["ev3502.akb"],
            },
            CgEntry {
                index: 303,
                layers: &["ev3502.akb", "ev3500_h01.akb"],
            },
            CgEntry {
                index: 304,
                layers: &["ev3503.akb"],
            },
            CgEntry {
                index: 305,
                layers: &["ev3504.akb"],
            },
            CgEntry {
                index: 306,
                layers: &["ev3504.akb", "ev3500_h01.akb"],
            },
            CgEntry {
                index: 307,
                layers: &["ev3504.akb", "ev3500_h02.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3600.akb",
        entries: &[
            CgEntry {
                index: 308,
                layers: &["ev3600.akb"],
            },
            CgEntry {
                index: 309,
                layers: &["ev3601.akb"],
            },
            CgEntry {
                index: 310,
                layers: &["ev3602.akb", "ev3600_h01.akb"],
            },
            CgEntry {
                index: 311,
                layers: &["ev3602.akb", "ev3600_h02.akb"],
            },
            CgEntry {
                index: 312,
                layers: &["ev3602.akb", "ev3600_h03.akb"],
            },
            CgEntry {
                index: 313,
                layers: &["ev3603.akb"],
            },
            CgEntry {
                index: 314,
                layers: &["ev3603.akb", "ev3600_h04.akb"],
            },
            CgEntry {
                index: 315,
                layers: &["ev3604.akb"],
            },
            CgEntry {
                index: 316,
                layers: &["ev3604.akb", "ev3600_h01.akb"],
            },
            CgEntry {
                index: 317,
                layers: &["ev3604.akb", "ev3600_h02.akb"],
            },
            CgEntry {
                index: 318,
                layers: &["ev3604.akb", "ev3600_h03.akb"],
            },
            CgEntry {
                index: 319,
                layers: &["ev3605.akb", "ev3600_h03.akb"],
            },
            CgEntry {
                index: 320,
                layers: &["ev3605.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3700.akb",
        entries: &[
            CgEntry {
                index: 321,
                layers: &["ev3700.akb"],
            },
            CgEntry {
                index: 322,
                layers: &["ev3701.akb"],
            },
            CgEntry {
                index: 323,
                layers: &["ev3701.akb", "ev3702_h01.akb"],
            },
            CgEntry {
                index: 324,
                layers: &["ev3702.akb", "ev3702_h01.akb", "ev3702_h11.akb"],
            },
            CgEntry {
                index: 325,
                layers: &["ev3702.akb", "ev3702_h01.akb", "ev3702_h12.akb"],
            },
            CgEntry {
                index: 326,
                layers: &["ev3702.akb", "ev3702_h02.akb", "ev3702_h12.akb"],
            },
            CgEntry {
                index: 327,
                layers: &["ev3702.akb", "ev3702_h02.akb", "ev3702_h03.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2800.akb",
        entries: &[
            CgEntry {
                index: 328,
                layers: &["ev2800.akb"],
            },
            CgEntry {
                index: 329,
                layers: &["ev2801.akb"],
            },
            CgEntry {
                index: 330,
                layers: &["ev2801.akb", "ev2801_h02.akb"],
            },
            CgEntry {
                index: 331,
                layers: &["ev2801.akb", "ev2801_h03.akb"],
            },
            CgEntry {
                index: 332,
                layers: &["ev2800.akb", "ev2800_h02.akb"],
            },
            CgEntry {
                index: 333,
                layers: &["ev2800.akb", "ev2800_h03.akb"],
            },
            CgEntry {
                index: 334,
                layers: &["ev2800.akb", "ev2800_h04.akb"],
            },
            CgEntry {
                index: 335,
                layers: &["ev2800.akb", "ev2800_h05.akb"],
            },
            CgEntry {
                index: 336,
                layers: &["ev2800.akb", "ev2800_h06.akb"],
            },
            CgEntry {
                index: 337,
                layers: &["ev2800.akb", "ev2800_h02.akb", "ev2800_ho.akb"],
            },
            CgEntry {
                index: 338,
                layers: &["ev2800.akb", "ev2800_h09.akb", "ev2800_ho.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3200.akb",
        entries: &[
            CgEntry {
                index: 339,
                layers: &["ev3200.akb", "ev3200_h01.akb"],
            },
            CgEntry {
                index: 340,
                layers: &["ev3200.akb"],
            },
            CgEntry {
                index: 341,
                layers: &["ev3200.akb", "ev3200_ho1.akb"],
            },
            CgEntry {
                index: 342,
                layers: &["ev3200.akb", "ev3200_h02.akb", "ev3200_ho1.akb"],
            },
            CgEntry {
                index: 343,
                layers: &["ev3200.akb", "ev3200_h03.akb", "ev3200_ho1.akb"],
            },
            CgEntry {
                index: 344,
                layers: &["ev3200.akb", "ev3200_h02.akb", "ev3200_ho2.akb"],
            },
            CgEntry {
                index: 345,
                layers: &["ev3200.akb", "ev3200_ho2.akb"],
            },
            CgEntry {
                index: 346,
                layers: &["ev3202.akb", "ev3200_h04.akb", "ev3200_ho2.akb"],
            },
            CgEntry {
                index: 347,
                layers: &["ev3202.akb", "ev3200_h03.akb", "ev3200_ho2.akb"],
            },
            CgEntry {
                index: 348,
                layers: &["ev3203.akb", "ev3203_h05.akb", "ev3200_ho2.akb"],
            },
            CgEntry {
                index: 349,
                layers: &["ev3204.akb", "ev3204_h03.akb", "ev3200_ho2.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3300.akb",
        entries: &[
            CgEntry {
                index: 350,
                layers: &["ev3300.akb"],
            },
            CgEntry {
                index: 351,
                layers: &["ev3300.akb", "ev3300_h02.akb"],
            },
            CgEntry {
                index: 352,
                layers: &["ev3301.akb"],
            },
            CgEntry {
                index: 353,
                layers: &["ev3302.akb", "ev3300_h01.akb"],
            },
            CgEntry {
                index: 354,
                layers: &["ev3303.akb", "ev3300_h01.akb"],
            },
            CgEntry {
                index: 355,
                layers: &["ev3303.akb", "ev3300_h02.akb"],
            },
            CgEntry {
                index: 356,
                layers: &["ev3304.akb", "ev3300_h03.akb"],
            },
            CgEntry {
                index: 357,
                layers: &["ev3304.akb"],
            },
            CgEntry {
                index: 358,
                layers: &["ev3305.akb"],
            },
            CgEntry {
                index: 359,
                layers: &["ev3306.akb", "ev3300_h01.akb"],
            },
            CgEntry {
                index: 360,
                layers: &["ev3306.akb", "ev3300_h02.akb"],
            },
            CgEntry {
                index: 361,
                layers: &["ev3307.akb", "ev3300_h03.akb"],
            },
            CgEntry {
                index: 362,
                layers: &["ev3308.akb", "ev3300_h04.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3400.akb",
        entries: &[
            CgEntry {
                index: 363,
                layers: &["ev3400.akb"],
            },
            CgEntry {
                index: 364,
                layers: &["ev3400.akb", "ev3400_h01.akb"],
            },
            CgEntry {
                index: 365,
                layers: &["ev3400.akb", "ev3400_h02.akb"],
            },
            CgEntry {
                index: 366,
                layers: &["ev3400.akb", "ev3400_h03.akb"],
            },
            CgEntry {
                index: 367,
                layers: &["ev3400.akb", "ev3400_h04.akb"],
            },
            CgEntry {
                index: 368,
                layers: &["ev3400.akb", "ev3400_h05.akb"],
            },
            CgEntry {
                index: 369,
                layers: &["ev3400.akb", "ev3400_h03.akb", "ev3400_ho.akb"],
            },
            CgEntry {
                index: 370,
                layers: &["ev3400.akb", "ev3400_h02.akb", "ev3400_ho.akb"],
            },
            CgEntry {
                index: 371,
                layers: &["ev3400.akb", "ev3400_h04.akb", "ev3400_ho.akb"],
            },
            CgEntry {
                index: 372,
                layers: &["ev3401.akb", "ev3400_h06.akb"],
            },
            CgEntry {
                index: 373,
                layers: &["ev3401.akb", "ev3400_h07.akb"],
            },
            CgEntry {
                index: 374,
                layers: &["ev3400.akb", "ev3400_h06.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev2900.akb",
        entries: &[
            CgEntry {
                index: 375,
                layers: &["ev2900.akb", "ev2900_h01.akb"],
            },
            CgEntry {
                index: 376,
                layers: &["ev2900.akb", "ev2900_h02.akb"],
            },
            CgEntry {
                index: 377,
                layers: &["ev2900.akb", "ev2900_h03.akb"],
            },
            CgEntry {
                index: 378,
                layers: &["ev2900.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6303.akb",
        entries: &[
            CgEntry {
                index: 379,
                layers: &["ev6303.akb"],
            },
            CgEntry {
                index: 380,
                layers: &["ev6300.akb"],
            },
            CgEntry {
                index: 381,
                layers: &["ev6300.akb", "ev6300_h01.akb"],
            },
            CgEntry {
                index: 382,
                layers: &["ev6300.akb", "ev6300_h02.akb"],
            },
            CgEntry {
                index: 384,
                layers: &["ev6300.akb", "ev6300_h06.akb"],
            },
            CgEntry {
                index: 385,
                layers: &["ev6300.akb", "ev6300_h04.akb"],
            },
            CgEntry {
                index: 386,
                layers: &["ev6300.akb", "ev6300_h05.akb"],
            },
            CgEntry {
                index: 387,
                layers: &["ev6300.akb", "ev6300_h03.akb"],
            },
            CgEntry {
                index: 388,
                layers: &["ev6300.akb", "ev6300_h06.akb", "ev6301.akb"],
            },
            CgEntry {
                index: 389,
                layers: &["ev6300.akb", "ev6300_h03.akb", "ev6302.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3800.akb",
        entries: &[
            CgEntry {
                index: 390,
                layers: &["ev3800.akb"],
            },
            CgEntry {
                index: 391,
                layers: &["ev3800.akb", "ev3800_h11.akb"],
            },
            CgEntry {
                index: 392,
                layers: &["ev3800.akb", "ev3800_h01.akb", "ev3800_h11.akb"],
            },
            CgEntry {
                index: 393,
                layers: &["ev3800.akb", "ev3800_h02.akb", "ev3800_h11.akb"],
            },
            CgEntry {
                index: 394,
                layers: &["ev3800.akb", "ev3800_h03.akb", "ev3800_h11.akb"],
            },
            CgEntry {
                index: 395,
                layers: &["ev3800.akb", "ev3800_h03.akb", "ev3800_h12.akb"],
            },
            CgEntry {
                index: 396,
                layers: &["ev3800.akb", "ev3800_h02.akb", "ev3800_h12.akb"],
            },
            CgEntry {
                index: 397,
                layers: &["ev3800.akb", "ev3800_h02.akb", "ev3800_h13.akb"],
            },
            CgEntry {
                index: 398,
                layers: &["ev3800.akb", "ev3800_h01.akb", "ev3800_h13.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev3900.akb",
        entries: &[
            CgEntry {
                index: 399,
                layers: &["ev3900.akb"],
            },
            CgEntry {
                index: 400,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h01.akb",
                    "ev3900_h11.akb",
                    "ev3900_h21.akb",
                ],
            },
            CgEntry {
                index: 401,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h02.akb",
                    "ev3900_h11.akb",
                    "ev3900_h21.akb",
                ],
            },
            CgEntry {
                index: 402,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h11.akb",
                    "ev3900_h21.akb",
                ],
            },
            CgEntry {
                index: 403,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h12.akb",
                    "ev3900_h21.akb",
                ],
            },
            CgEntry {
                index: 404,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h02.akb",
                    "ev3900_h12.akb",
                    "ev3900_h21.akb",
                ],
            },
            CgEntry {
                index: 405,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h11.akb",
                    "ev3900_h22.akb",
                ],
            },
            CgEntry {
                index: 406,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h13.akb",
                    "ev3900_h22.akb",
                ],
            },
            CgEntry {
                index: 407,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h02.akb",
                    "ev3900_h13.akb",
                    "ev3900_h22.akb",
                ],
            },
            CgEntry {
                index: 408,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h12.akb",
                    "ev3900_h22.akb",
                ],
            },
            CgEntry {
                index: 409,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h12.akb",
                    "ev3900_h23.akb",
                ],
            },
            CgEntry {
                index: 410,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h13.akb",
                    "ev3900_h21.akb",
                ],
            },
            CgEntry {
                index: 411,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h01.akb",
                    "ev3900_h11.akb",
                    "ev3900_h23.akb",
                ],
            },
            CgEntry {
                index: 412,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h01.akb",
                    "ev3900_h12.akb",
                    "ev3900_h23.akb",
                ],
            },
            CgEntry {
                index: 413,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h01.akb",
                    "ev3900_h13.akb",
                    "ev3900_h23.akb",
                ],
            },
            CgEntry {
                index: 414,
                layers: &[
                    "ev3900.akb",
                    "ev3900_h03.akb",
                    "ev3900_h13.akb",
                    "ev3900_h23.akb",
                ],
            },
            CgEntry {
                index: 415,
                layers: &["ev3901.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4000.akb",
        entries: &[
            CgEntry {
                index: 416,
                layers: &["ev4000.akb"],
            },
            CgEntry {
                index: 417,
                layers: &["ev4000.akb", "ev4000_h01.akb"],
            },
            CgEntry {
                index: 418,
                layers: &["ev4001.akb", "ev4000_h02.akb"],
            },
            CgEntry {
                index: 419,
                layers: &["ev4001.akb", "ev4000_h03.akb"],
            },
            CgEntry {
                index: 420,
                layers: &["ev4001.akb", "ev4000_h04.akb"],
            },
            CgEntry {
                index: 421,
                layers: &["ev4001.akb"],
            },
            CgEntry {
                index: 422,
                layers: &["ev4001.akb", "ev4000_h05.akb"],
            },
            CgEntry {
                index: 423,
                layers: &["ev4001.akb", "ev4000_h06.akb"],
            },
            CgEntry {
                index: 424,
                layers: &["ev4001.akb", "ev4000_h01.akb"],
            },
            CgEntry {
                index: 425,
                layers: &["ev4000.akb", "ev4000_h02.akb"],
            },
            CgEntry {
                index: 426,
                layers: &["ev4000.akb", "ev4000_h03.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4100.akb",
        entries: &[
            CgEntry {
                index: 427,
                layers: &["ev4100.akb"],
            },
            CgEntry {
                index: 428,
                layers: &[
                    "ev4105.akb",
                    "ev4100_h01.akb",
                    "ev4106.akb",
                    "ev4107.akb",
                    "ev4100_h11.akb",
                ],
            },
            CgEntry {
                index: 429,
                layers: &["ev4102.akb"],
            },
            CgEntry {
                index: 430,
                layers: &[
                    "ev4105.akb",
                    "ev4100_h02.akb",
                    "ev4106.akb",
                    "ev4107.akb",
                    "ev4100_h11.akb",
                ],
            },
            CgEntry {
                index: 431,
                layers: &["ev4105.akb"],
            },
            CgEntry {
                index: 432,
                layers: &["ev4103.akb", "ev4100_h03.akb", "ev4100_h12.akb"],
            },
            CgEntry {
                index: 433,
                layers: &["ev4105.akb", "ev4106.akb"],
            },
            CgEntry {
                index: 434,
                layers: &[
                    "ev4104.akb",
                    "ev4100_h04.akb",
                    "ev4106.akb",
                    "ev4100_h12.akb",
                ],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4200.akb",
        entries: &[
            CgEntry {
                index: 435,
                layers: &["ev4200.akb"],
            },
            CgEntry {
                index: 436,
                layers: &["ev4201.akb", "ev4200_h30a.akb"],
            },
            CgEntry {
                index: 437,
                layers: &[
                    "ev4202.akb",
                    "ev4200_h01a.akb",
                    "ev4202_h11.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 438,
                layers: &[
                    "ev4202.akb",
                    "ev4200_h01.akb",
                    "ev4202_h11.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 439,
                layers: &[
                    "ev4202.akb",
                    "ev4200_h01.akb",
                    "ev4202_h10a.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 440,
                layers: &[
                    "ev4201.akb",
                    "ev4200_h01a.akb",
                    "ev4200_h10a.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 441,
                layers: &["ev4200.akb", "ev4200_h30a.akb"],
            },
            CgEntry {
                index: 442,
                layers: &["ev4200.akb", "ev4200_h31.akb"],
            },
            CgEntry {
                index: 443,
                layers: &["ev4200.akb", "ev4200_h11.akb", "ev4200_h31.akb"],
            },
            CgEntry {
                index: 444,
                layers: &[
                    "ev4200.akb",
                    "ev4200_h01a.akb",
                    "ev4200_h11.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 445,
                layers: &[
                    "ev4200.akb",
                    "ev4200_h01a.akb",
                    "ev4200_h11.akb",
                    "ev4200_h20a.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 446,
                layers: &[
                    "ev4200.akb",
                    "ev4200_h01.akb",
                    "ev4200_h11.akb",
                    "ev4200_h20a.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 447,
                layers: &[
                    "ev4200.akb",
                    "ev4200_h01.akb",
                    "ev4200_h10a.akb",
                    "ev4200_h20a.akb",
                    "ev4200_h31.akb",
                ],
            },
            CgEntry {
                index: 448,
                layers: &[
                    "ev4200.akb",
                    "ev4200_h10a.akb",
                    "ev4200_h20a.akb",
                    "ev4200_h31.akb",
                ],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4300.akb",
        entries: &[
            CgEntry {
                index: 449,
                layers: &["ev4300.akb"],
            },
            CgEntry {
                index: 450,
                layers: &["ev4300.akb", "ev4300_h01.akb"],
            },
            CgEntry {
                index: 451,
                layers: &["ev4300.akb", "ev4300_h11.akb"],
            },
            CgEntry {
                index: 452,
                layers: &["ev4300.akb", "ev4300_h02.akb", "ev4300_h11.akb"],
            },
            CgEntry {
                index: 453,
                layers: &["ev4300.akb", "ev4300_h02.akb", "ev4300_h12.akb"],
            },
            CgEntry {
                index: 454,
                layers: &["ev4300.akb", "ev4300_h02.akb"],
            },
            CgEntry {
                index: 455,
                layers: &["ev4300.akb", "ev4300_h03.akb", "ev4300_h13.akb"],
            },
            CgEntry {
                index: 456,
                layers: &["ev4300.akb", "ev4300_h03.akb", "ev4300_h11.akb"],
            },
            CgEntry {
                index: 457,
                layers: &["ev4300.akb", "ev4300_h03.akb", "ev4300_h12.akb"],
            },
            CgEntry {
                index: 458,
                layers: &["ev4300.akb", "ev4300_h03.akb"],
            },
            CgEntry {
                index: 459,
                layers: &["ev4300.akb", "ev4300_h13.akb"],
            },
            CgEntry {
                index: 460,
                layers: &["ev4300.akb", "ev4300_h01.akb", "ev4300_h11.akb"],
            },
            CgEntry {
                index: 461,
                layers: &["ev4300.akb", "ev4300_h02.akb", "ev4300_h13.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4500.akb",
        entries: &[
            CgEntry {
                index: 462,
                layers: &["ev4500.akb"],
            },
            CgEntry {
                index: 463,
                layers: &["ev4500.akb", "ev4500_h01.akb"],
            },
            CgEntry {
                index: 464,
                layers: &["ev4501.akb", "ev4501_h02.akb"],
            },
            CgEntry {
                index: 465,
                layers: &["ev4501.akb", "ev4501_h03.akb"],
            },
            CgEntry {
                index: 466,
                layers: &["ev4501.akb", "ev4501_h01.akb"],
            },
            CgEntry {
                index: 467,
                layers: &["ev4502.akb"],
            },
            CgEntry {
                index: 468,
                layers: &["ev4503.akb"],
            },
            CgEntry {
                index: 469,
                layers: &["ev4503.akb", "ev4503_h04.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4603.akb",
        entries: &[
            CgEntry {
                index: 470,
                layers: &["ev4603.akb"],
            },
            CgEntry {
                index: 471,
                layers: &["ev4600.akb"],
            },
            CgEntry {
                index: 472,
                layers: &["ev4600.akb", "ev4600_h01.akb"],
            },
            CgEntry {
                index: 473,
                layers: &["ev4600.akb", "ev4600_h02.akb"],
            },
            CgEntry {
                index: 474,
                layers: &["ev4600.akb", "ev4600_h03.akb"],
            },
            CgEntry {
                index: 475,
                layers: &["ev4600.akb", "ev4600_h04.akb"],
            },
            CgEntry {
                index: 476,
                layers: &["ev4601.akb", "ev4600_h04.akb"],
            },
            CgEntry {
                index: 477,
                layers: &["ev4601.akb", "ev4600_h01.akb"],
            },
            CgEntry {
                index: 478,
                layers: &["ev4601.akb", "ev4600_h05.akb"],
            },
            CgEntry {
                index: 479,
                layers: &["ev4602.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4400.akb",
        entries: &[CgEntry {
            index: 480,
            layers: &["ev4400.akb"],
        }],
    },
    CgGroup {
        akb: "cg_ev4700.akb",
        entries: &[
            CgEntry {
                index: 481,
                layers: &["ev4700.akb"],
            },
            CgEntry {
                index: 482,
                layers: &["ev4701.akb", "ev4700_h01.akb"],
            },
            CgEntry {
                index: 483,
                layers: &["ev4701.akb", "ev4700_h02.akb"],
            },
            CgEntry {
                index: 484,
                layers: &["ev4702.akb", "ev4700_h01.akb"],
            },
            CgEntry {
                index: 485,
                layers: &["ev4702.akb"],
            },
            CgEntry {
                index: 486,
                layers: &["ev4702.akb", "ev4700_h05.akb"],
            },
            CgEntry {
                index: 487,
                layers: &["ev4702.akb", "ev4700_h03a.akb"],
            },
            CgEntry {
                index: 488,
                layers: &["ev4702.akb", "ev4700_h03.akb"],
            },
            CgEntry {
                index: 489,
                layers: &["ev4702.akb", "ev4700_h04.akb"],
            },
            CgEntry {
                index: 490,
                layers: &["ev4703.akb", "ev4700_h04.akb"],
            },
            CgEntry {
                index: 491,
                layers: &["ev4704.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4800.akb",
        entries: &[
            CgEntry {
                index: 492,
                layers: &["ev4800.akb"],
            },
            CgEntry {
                index: 493,
                layers: &["ev4801.akb", "ev4800_h01.akb"],
            },
            CgEntry {
                index: 494,
                layers: &["ev4801.akb", "ev4800_h02.akb"],
            },
            CgEntry {
                index: 495,
                layers: &["ev4802.akb", "ev4800_h03.akb"],
            },
            CgEntry {
                index: 496,
                layers: &["ev4802.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev4900.akb",
        entries: &[
            CgEntry {
                index: 497,
                layers: &["ev4900.akb"],
            },
            CgEntry {
                index: 498,
                layers: &["ev4903.akb", "ev4900_h01.akb"],
            },
            CgEntry {
                index: 499,
                layers: &["ev4901.akb"],
            },
            CgEntry {
                index: 500,
                layers: &["ev4902.akb", "ev4900_h02.akb", "ev4900_h12.akb"],
            },
            CgEntry {
                index: 501,
                layers: &["ev4900.akb", "ev4900_h03.akb", "ev4900_h12.akb"],
            },
            CgEntry {
                index: 502,
                layers: &["ev4903.akb", "ev4900_h05.akb", "ev4900_h15.akb"],
            },
            CgEntry {
                index: 503,
                layers: &["ev4903.akb", "ev4900_h01.akb", "ev4900_h15.akb"],
            },
            CgEntry {
                index: 504,
                layers: &["ev4903.akb", "ev4900_h01.akb", "ev4900_h14.akb"],
            },
            CgEntry {
                index: 505,
                layers: &["ev4903.akb", "ev4900_h06.akb", "ev4900_h14.akb"],
            },
            CgEntry {
                index: 506,
                layers: &["ev4903.akb", "ev4900_h04.akb", "ev4900_h15.akb"],
            },
            CgEntry {
                index: 507,
                layers: &["ev4903.akb", "ev4900_h04.akb", "ev4900_h14.akb"],
            },
            CgEntry {
                index: 508,
                layers: &["ev4903.akb", "ev4900_h05.akb", "ev4900_h14.akb"],
            },
            CgEntry {
                index: 509,
                layers: &["ev4900.akb", "ev4900_h05.akb"],
            },
            CgEntry {
                index: 510,
                layers: &["ev4900.akb", "ev4900_h05.akb", "ev4900_h13.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5404.akb",
        entries: &[
            CgEntry {
                index: 511,
                layers: &["ev5404.akb"],
            },
            CgEntry {
                index: 512,
                layers: &["ev5400.akb"],
            },
            CgEntry {
                index: 513,
                layers: &["ev5401.akb"],
            },
            CgEntry {
                index: 514,
                layers: &["ev5400.akb", "ev5400_h01.akb"],
            },
            CgEntry {
                index: 515,
                layers: &["ev5400.akb", "ev5400_h02.akb"],
            },
            CgEntry {
                index: 556,
                layers: &["ev5403.akb", "ev5400_h01.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5000.akb",
        entries: &[CgEntry {
            index: 516,
            layers: &["ev5000.akb"],
        }],
    },
    CgGroup {
        akb: "cg_ev5100.akb",
        entries: &[
            CgEntry {
                index: 517,
                layers: &["ev5100.akb"],
            },
            CgEntry {
                index: 518,
                layers: &["ev5100.akb", "ev5100_h01.akb"],
            },
            CgEntry {
                index: 519,
                layers: &["ev5100.akb", "ev5100_h03.akb"],
            },
            CgEntry {
                index: 520,
                layers: &["ev5100.akb", "ev5100_h03.akb", "ev5100_h11.akb"],
            },
            CgEntry {
                index: 521,
                layers: &["ev5100.akb", "ev5100_h01.akb", "ev5100_h11.akb"],
            },
            CgEntry {
                index: 522,
                layers: &["ev5100.akb", "ev5100_h02.akb"],
            },
            CgEntry {
                index: 523,
                layers: &["ev5100.akb", "ev5100_h02.akb", "ev5100_h12.akb"],
            },
            CgEntry {
                index: 524,
                layers: &["ev5100.akb", "ev5100_h12.akb"],
            },
            CgEntry {
                index: 525,
                layers: &["ev5100.akb", "ev5100_h03.akb", "ev5100_h12.akb"],
            },
            CgEntry {
                index: 526,
                layers: &["ev5100.akb", "ev5100_h02.akb", "ev5100_h13.akb"],
            },
            CgEntry {
                index: 527,
                layers: &["ev5100.akb", "ev5100_h03.akb", "ev5100_h13.akb"],
            },
            CgEntry {
                index: 528,
                layers: &["ev5100.akb", "ev5100_h02.akb", "ev5100_h11.akb"],
            },
            CgEntry {
                index: 529,
                layers: &["ev5101.akb", "ev5100_h01.akb", "ev5100_h11.akb"],
            },
            CgEntry {
                index: 530,
                layers: &["ev5101.akb", "ev5100_h01.akb"],
            },
            CgEntry {
                index: 531,
                layers: &["ev5101.akb", "ev5100_h02.akb"],
            },
            CgEntry {
                index: 532,
                layers: &["ev5101.akb", "ev5100_h03.akb"],
            },
            CgEntry {
                index: 533,
                layers: &["ev5101.akb", "ev5100_h03.akb", "ev5100_h12.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5200.akb",
        entries: &[
            CgEntry {
                index: 534,
                layers: &["ev5200.akb"],
            },
            CgEntry {
                index: 535,
                layers: &["ev5200.akb", "ev5200_h11.akb"],
            },
            CgEntry {
                index: 536,
                layers: &["ev5200.akb", "ev5200_h11.akb", "ev5200_h21.akb"],
            },
            CgEntry {
                index: 537,
                layers: &["ev5200.akb", "ev5200_h12.akb", "ev5200_h21.akb"],
            },
            CgEntry {
                index: 538,
                layers: &[
                    "ev5200.akb",
                    "ev5200_h01.akb",
                    "ev5200_h12.akb",
                    "ev5200_h21.akb",
                ],
            },
            CgEntry {
                index: 539,
                layers: &[
                    "ev5200.akb",
                    "ev5200_h01.akb",
                    "ev5200_h11.akb",
                    "ev5200_h21.akb",
                ],
            },
            CgEntry {
                index: 540,
                layers: &["ev5201.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5301.akb",
        entries: &[
            CgEntry {
                index: 541,
                layers: &["ev5301.akb", "ev5301_h11.akb"],
            },
            CgEntry {
                index: 542,
                layers: &["ev5301.akb", "ev5301_h02.akb", "ev5301_h11.akb"],
            },
            CgEntry {
                index: 543,
                layers: &["ev5301.akb", "ev5301_h01.akb", "ev5301_h12.akb"],
            },
            CgEntry {
                index: 544,
                layers: &["ev5301.akb", "ev5301_h12.akb"],
            },
            CgEntry {
                index: 545,
                layers: &["ev5300.akb"],
            },
            CgEntry {
                index: 546,
                layers: &["ev5300.akb", "ev5300_h01.akb"],
            },
            CgEntry {
                index: 547,
                layers: &["ev5300.akb", "ev5300_h01.akb", "ev5300_h13.akb"],
            },
            CgEntry {
                index: 548,
                layers: &["ev5300.akb", "ev5300_h01.akb", "ev5300_h14.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5500.akb",
        entries: &[
            CgEntry {
                index: 549,
                layers: &["ev5500.akb"],
            },
            CgEntry {
                index: 550,
                layers: &["ev5500.akb", "ev5500_h01.akb"],
            },
            CgEntry {
                index: 551,
                layers: &["ev5501.akb"],
            },
            CgEntry {
                index: 552,
                layers: &["ev5501.akb", "ev5500_h02.akb"],
            },
            CgEntry {
                index: 553,
                layers: &["ev5501.akb", "ev5500_h03.akb"],
            },
            CgEntry {
                index: 554,
                layers: &["ev5502.akb", "ev5500_h01.akb"],
            },
            CgEntry {
                index: 555,
                layers: &["ev5502.akb", "ev5503.akb"],
            },
            CgEntry {
                index: 557,
                layers: &[
                    "ev5502.akb",
                    "ev5500_h01.akb",
                    "ev5503.akb",
                    "ev5503_h01.akb",
                ],
            },
            CgEntry {
                index: 558,
                layers: &[
                    "ev5502.akb",
                    "ev5500_h01.akb",
                    "ev5503.akb",
                    "ev5503_h02.akb",
                ],
            },
            CgEntry {
                index: 559,
                layers: &[
                    "ev5502.akb",
                    "ev5500_h01.akb",
                    "ev5504.akb",
                    "ev5504_h02.akb",
                ],
            },
            CgEntry {
                index: 560,
                layers: &["bg9900.akb", "ev5504.akb", "ev5504_h03.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5600.akb",
        entries: &[
            CgEntry {
                index: 561,
                layers: &["ev5600.akb"],
            },
            CgEntry {
                index: 562,
                layers: &["ev5600.akb", "ev5600_h01.akb"],
            },
            CgEntry {
                index: 563,
                layers: &["ev5600.akb", "ev5600_h02.akb"],
            },
            CgEntry {
                index: 564,
                layers: &["ev5600.akb", "ev5600_h03.akb"],
            },
            CgEntry {
                index: 565,
                layers: &["ev5600.akb", "ev5600_h04.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5900.akb",
        entries: &[
            CgEntry {
                index: 736,
                layers: &["ev5900.akb", "ev5901_h00.akb"],
            },
            CgEntry {
                index: 737,
                layers: &["ev5900.akb", "ev5901_h04.akb"],
            },
            CgEntry {
                index: 738,
                layers: &["ev5900.akb", "ev5901_h05.akb"],
            },
            CgEntry {
                index: 739,
                layers: &["ev5900_h04.akb", "ev5901_h01.akb"],
            },
            CgEntry {
                index: 740,
                layers: &["ev5900_h05.akb", "ev5901_h01.akb"],
            },
            CgEntry {
                index: 741,
                layers: &["ev5901.akb", "ev5901_h01.akb"],
            },
            CgEntry {
                index: 742,
                layers: &["ev5900_h05.akb", "ev5901_h04.akb"],
            },
            CgEntry {
                index: 743,
                layers: &["ev5900_h05.akb", "ev5901_h00.akb"],
            },
            CgEntry {
                index: 744,
                layers: &["ev5900_h04.akb", "ev5901_h03.akb"],
            },
            CgEntry {
                index: 745,
                layers: &["ev5900_h05.akb", "ev5901_h05.akb"],
            },
            CgEntry {
                index: 746,
                layers: &["ev5902.akb", "ev5901_h01.akb"],
            },
            CgEntry {
                index: 747,
                layers: &["ev5900_h05.akb", "ev5901_h02.akb"],
            },
            CgEntry {
                index: 748,
                layers: &["ev5902.akb", "ev5901_h00.akb"],
            },
            CgEntry {
                index: 749,
                layers: &["ev5903.akb", "ev5901_h01.akb"],
            },
            CgEntry {
                index: 750,
                layers: &["ev5903.akb", "ev5901_h03.akb"],
            },
            CgEntry {
                index: 751,
                layers: &["ev5903.akb", "ev5901_h05.akb"],
            },
            CgEntry {
                index: 752,
                layers: &["ev5904_h05.akb", "ev5905_h02.akb"],
            },
            CgEntry {
                index: 753,
                layers: &["ev5904_h05.akb", "ev5905_h00.akb"],
            },
            CgEntry {
                index: 754,
                layers: &["ev5904_h05.akb", "ev5905_h05.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6000.akb",
        entries: &[
            CgEntry {
                index: 755,
                layers: &["ev6000.akb"],
            },
            CgEntry {
                index: 756,
                layers: &["ev6001.akb"],
            },
            CgEntry {
                index: 757,
                layers: &["ev6001.akb", "ev6000_h02.akb"],
            },
            CgEntry {
                index: 758,
                layers: &["ev6001.akb", "ev6000_h01.akb"],
            },
            CgEntry {
                index: 759,
                layers: &["ev6002.akb"],
            },
            CgEntry {
                index: 760,
                layers: &["ev6002.akb", "ev6000_h02.akb"],
            },
            CgEntry {
                index: 761,
                layers: &["ev6002.akb", "ev6000_h01.akb"],
            },
            CgEntry {
                index: 762,
                layers: &["ev6000.akb", "ev6000_h01.akb"],
            },
            CgEntry {
                index: 763,
                layers: &["ev6000.akb", "ev6000_h03.akb"],
            },
            CgEntry {
                index: 764,
                layers: &["ev6003.akb", "ev6000_h04.akb"],
            },
            CgEntry {
                index: 765,
                layers: &["ev6003.akb", "ev6000_h05.akb"],
            },
            CgEntry {
                index: 766,
                layers: &["ev6003.akb", "ev6000_h01.akb"],
            },
            CgEntry {
                index: 767,
                layers: &["ev6004.akb", "ev6000_h04.akb"],
            },
            CgEntry {
                index: 768,
                layers: &["ev6005.akb", "ev6000_h04.akb"],
            },
            CgEntry {
                index: 769,
                layers: &["ev6006.akb", "ev6000_h01.akb"],
            },
            CgEntry {
                index: 770,
                layers: &["ev6006.akb", "ev6000_h06.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6100.akb",
        entries: &[
            CgEntry {
                index: 771,
                layers: &["ev6100.akb"],
            },
            CgEntry {
                index: 772,
                layers: &["ev6100.akb", "ev6100_h01.akb"],
            },
            CgEntry {
                index: 773,
                layers: &["ev6100.akb", "ev6100_h02.akb"],
            },
            CgEntry {
                index: 774,
                layers: &["ev6100.akb", "ev6100_h03.akb"],
            },
            CgEntry {
                index: 775,
                layers: &["ev6100.akb", "ev6100_h04.akb"],
            },
            CgEntry {
                index: 776,
                layers: &["ev6100.akb", "ev6100_h05.akb"],
            },
            CgEntry {
                index: 777,
                layers: &["ev6101.akb", "ev6100_h06.akb"],
            },
            CgEntry {
                index: 778,
                layers: &["ev6100.akb", "ev6100_h07.akb"],
            },
            CgEntry {
                index: 779,
                layers: &["ev6100.akb", "ev6100_h08.akb"],
            },
            CgEntry {
                index: 780,
                layers: &["ev6100.akb", "ev6100_h08.akb", "ev6102.akb"],
            },
            CgEntry {
                index: 781,
                layers: &[
                    "ev6100.akb",
                    "ev6100_h08.akb",
                    "ev6102.akb",
                    "ev6102_h01.akb",
                ],
            },
            CgEntry {
                index: 782,
                layers: &[
                    "ev6100.akb",
                    "ev6100_h08.akb",
                    "ev6102.akb",
                    "ev6102_h01.akb",
                    "ev6102_h11.akb",
                ],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5800.akb",
        entries: &[
            CgEntry {
                index: 566,
                layers: &["ev5800.akb"],
            },
            CgEntry {
                index: 567,
                layers: &["ev5800.akb", "ev5800_h01.akb"],
            },
            CgEntry {
                index: 568,
                layers: &["ev5801.akb", "ev5800_h02.akb"],
            },
            CgEntry {
                index: 569,
                layers: &["ev5802.akb"],
            },
            CgEntry {
                index: 570,
                layers: &["ev5802.akb", "ev5800_h03.akb"],
            },
            CgEntry {
                index: 571,
                layers: &["ev5802.akb", "ev5800_h04.akb"],
            },
            CgEntry {
                index: 572,
                layers: &["ev5803.akb", "ev5800_h05.akb"],
            },
            CgEntry {
                index: 573,
                layers: &["ev5803.akb", "ev5800_h06.akb"],
            },
            CgEntry {
                index: 574,
                layers: &["ev5804.akb", "ev5800_h02.akb"],
            },
            CgEntry {
                index: 575,
                layers: &["ev5804.akb", "ev5800_h07.akb"],
            },
            CgEntry {
                index: 576,
                layers: &["ev5804.akb", "ev5800_h08.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev5700.akb",
        entries: &[
            CgEntry {
                index: 577,
                layers: &["ev5700.akb"],
            },
            CgEntry {
                index: 578,
                layers: &["ev5700.akb", "ev5700_h11.akb"],
            },
            CgEntry {
                index: 579,
                layers: &["ev5701.akb", "ev5700_h12.akb"],
            },
            CgEntry {
                index: 580,
                layers: &["ev5701.akb", "ev5700_h01.akb", "ev5700_h12.akb"],
            },
            CgEntry {
                index: 581,
                layers: &["ev5701.akb", "ev5700_h01.akb", "ev5700_h11.akb"],
            },
            CgEntry {
                index: 582,
                layers: &["ev5701.akb", "ev5700_h01.akb", "ev5700_h13.akb"],
            },
            CgEntry {
                index: 583,
                layers: &["ev5702.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7504.akb",
        entries: &[
            CgEntry {
                index: 584,
                layers: &["ev7504.akb"],
            },
            CgEntry {
                index: 585,
                layers: &["ev7500.akb"],
            },
            CgEntry {
                index: 586,
                layers: &["ev7501.akb"],
            },
            CgEntry {
                index: 587,
                layers: &["ev7503.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6200.akb",
        entries: &[
            CgEntry {
                index: 588,
                layers: &["ev6200.akb"],
            },
            CgEntry {
                index: 589,
                layers: &["ev6200.akb", "ev6201.akb"],
            },
            CgEntry {
                index: 590,
                layers: &["ev6200.akb", "ev6201.akb", "ev6200_h21.akb"],
            },
            CgEntry {
                index: 591,
                layers: &["ev6200.akb", "ev6201.akb", "ev6200_h21.akb", "ev6202.akb"],
            },
            CgEntry {
                index: 592,
                layers: &["ev6200.akb", "ev6200_h02.akb", "ev6200_h12.akb"],
            },
            CgEntry {
                index: 593,
                layers: &["ev6200.akb", "ev6201.akb", "ev6200_h12.akb"],
            },
            CgEntry {
                index: 594,
                layers: &["ev6200.akb", "ev6203.akb"],
            },
            CgEntry {
                index: 595,
                layers: &["ev6204.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6506.akb",
        entries: &[
            CgEntry {
                index: 596,
                layers: &["ev6506.akb"],
            },
            CgEntry {
                index: 597,
                layers: &["ev6500.akb"],
            },
            CgEntry {
                index: 598,
                layers: &["ev6500.akb", "ev6500_h01.akb"],
            },
            CgEntry {
                index: 599,
                layers: &["ev6501.akb"],
            },
            CgEntry {
                index: 600,
                layers: &["ev6501.akb", "ev6501_h04.akb"],
            },
            CgEntry {
                index: 601,
                layers: &["ev6501.akb", "ev6501_h05.akb"],
            },
            CgEntry {
                index: 602,
                layers: &["ev6502.akb", "ev6501_h02.akb"],
            },
            CgEntry {
                index: 603,
                layers: &["ev6502.akb", "ev6501_h05.akb"],
            },
            CgEntry {
                index: 604,
                layers: &["ev6507.akb"],
            },
            CgEntry {
                index: 605,
                layers: &["ev6504.akb"],
            },
            CgEntry {
                index: 606,
                layers: &["ev6504.akb", "ev6504_h07.akb"],
            },
            CgEntry {
                index: 607,
                layers: &["ev6504.akb", "ev6504_h06.akb"],
            },
            CgEntry {
                index: 608,
                layers: &["ev6504.akb", "ev6504_h08.akb"],
            },
            CgEntry {
                index: 609,
                layers: &["ev6504.akb", "ev6504_h09.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6401.akb",
        entries: &[
            CgEntry {
                index: 610,
                layers: &["ev6401.akb"],
            },
            CgEntry {
                index: 611,
                layers: &["ev6400.akb"],
            },
            CgEntry {
                index: 612,
                layers: &["ev6404.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6800.akb",
        entries: &[
            CgEntry {
                index: 613,
                layers: &["ev6800.akb"],
            },
            CgEntry {
                index: 614,
                layers: &["ev6801.akb"],
            },
            CgEntry {
                index: 615,
                layers: &["ev6802.akb"],
            },
            CgEntry {
                index: 616,
                layers: &["ev6801.akb", "ev6803.akb"],
            },
            CgEntry {
                index: 617,
                layers: &["ev6801.akb", "ev6803.akb", "ev6804.akb"],
            },
            CgEntry {
                index: 618,
                layers: &["ev6805.akb"],
            },
            CgEntry {
                index: 619,
                layers: &["ev6806.akb"],
            },
            CgEntry {
                index: 620,
                layers: &["ev6807.akb"],
            },
            CgEntry {
                index: 621,
                layers: &["ev6807.akb", "ev6804.akb"],
            },
            CgEntry {
                index: 622,
                layers: &["ev6808.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6600.akb",
        entries: &[
            CgEntry {
                index: 623,
                layers: &["ev6600.akb"],
            },
            CgEntry {
                index: 624,
                layers: &["ev6600.akb", "ev6600_h01.akb"],
            },
            CgEntry {
                index: 625,
                layers: &["ev6600.akb", "ev6600_h02.akb"],
            },
            CgEntry {
                index: 626,
                layers: &["ev6600.akb", "ev6600_h03.akb"],
            },
            CgEntry {
                index: 627,
                layers: &["ev6600.akb", "ev6600_h04.akb"],
            },
            CgEntry {
                index: 628,
                layers: &["ev6600.akb", "ev6600_h05.akb"],
            },
            CgEntry {
                index: 629,
                layers: &["ev6600.akb", "ev6600_h01.akb", "ev6600_ho1.akb"],
            },
            CgEntry {
                index: 630,
                layers: &["ev6600.akb", "ev6600_ho1.akb"],
            },
            CgEntry {
                index: 631,
                layers: &["ev6600.akb", "ev6600_h06.akb", "ev6600_ho2.akb"],
            },
            CgEntry {
                index: 632,
                layers: &["ev6600.akb", "ev6600_h07.akb", "ev6600_ho2.akb"],
            },
            CgEntry {
                index: 633,
                layers: &["ev6600.akb", "ev6600_h08.akb", "ev6600_ho1.akb"],
            },
            CgEntry {
                index: 634,
                layers: &["ev6600.akb", "ev6600_h07.akb", "ev6600_ho1.akb"],
            },
            CgEntry {
                index: 635,
                layers: &["ev6600.akb", "ev6600_h09.akb", "ev6600_ho2.akb"],
            },
            CgEntry {
                index: 636,
                layers: &["ev6600.akb", "ev6600_h08.akb", "ev6600_ho2.akb"],
            },
            CgEntry {
                index: 637,
                layers: &["ev6601.akb", "ev6600_h06.akb", "ev6600_ho2.akb"],
            },
            CgEntry {
                index: 638,
                layers: &["ev6601.akb", "ev6600_h04.akb", "ev6600_ho2.akb"],
            },
            CgEntry {
                index: 639,
                layers: &["ev6601.akb", "ev6600_ho2.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6700.akb",
        entries: &[
            CgEntry {
                index: 640,
                layers: &["ev6700.akb"],
            },
            CgEntry {
                index: 641,
                layers: &["ev6701.akb", "ev6700_h01.akb"],
            },
            CgEntry {
                index: 642,
                layers: &["ev6702.akb", "ev6700_h02.akb"],
            },
            CgEntry {
                index: 643,
                layers: &["ev6703.akb", "ev6700_h03.akb"],
            },
            CgEntry {
                index: 644,
                layers: &["ev6704.akb", "ev6700_h04.akb"],
            },
            CgEntry {
                index: 645,
                layers: &["ev6704.akb"],
            },
            CgEntry {
                index: 646,
                layers: &["ev6705.akb", "ev6700_h05.akb"],
            },
            CgEntry {
                index: 647,
                layers: &["ev6705.akb", "ev6700_h01.akb"],
            },
            CgEntry {
                index: 648,
                layers: &["ev6705.akb", "ev6700_h03.akb"],
            },
            CgEntry {
                index: 649,
                layers: &["ev6706.akb", "ev6700_h04.akb"],
            },
            CgEntry {
                index: 650,
                layers: &["ev6706.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7000.akb",
        entries: &[
            CgEntry {
                index: 651,
                layers: &["ev7000.akb"],
            },
            CgEntry {
                index: 652,
                layers: &["ev7000.akb", "ev7000_h01.akb"],
            },
            CgEntry {
                index: 653,
                layers: &["ev7000.akb", "ev7000_h02.akb"],
            },
            CgEntry {
                index: 654,
                layers: &["ev7000.akb", "ev7000_h03.akb"],
            },
            CgEntry {
                index: 655,
                layers: &["ev7000.akb", "ev7000_h04.akb"],
            },
            CgEntry {
                index: 656,
                layers: &["ev7000.akb", "ev7000_h05.akb"],
            },
            CgEntry {
                index: 657,
                layers: &["ev7000.akb", "ev7000_h06.akb"],
            },
            CgEntry {
                index: 658,
                layers: &["ev7000.akb", "ev7000_h07.akb"],
            },
            CgEntry {
                index: 659,
                layers: &["ev7001.akb", "ev7000_h07.akb"],
            },
            CgEntry {
                index: 660,
                layers: &["ev7001.akb", "ev7000_h08.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7100.akb",
        entries: &[
            CgEntry {
                index: 661,
                layers: &["ev7100.akb"],
            },
            CgEntry {
                index: 662,
                layers: &["ev7100.akb", "ev7100_h11.akb"],
            },
            CgEntry {
                index: 663,
                layers: &["ev7100.akb", "ev7100_h12.akb"],
            },
            CgEntry {
                index: 664,
                layers: &["ev7100.akb", "ev7100_h13.akb"],
            },
            CgEntry {
                index: 665,
                layers: &["ev7100.akb", "ev7100_h14.akb", "ev7100_h02.akb"],
            },
            CgEntry {
                index: 666,
                layers: &["ev7100.akb", "ev7100_h15.akb", "ev7100_h02.akb"],
            },
            CgEntry {
                index: 667,
                layers: &["ev7101.akb", "ev7100_h16.akb"],
            },
            CgEntry {
                index: 668,
                layers: &["ev7101.akb", "ev7100_h17.akb"],
            },
            CgEntry {
                index: 669,
                layers: &["ev7101.akb", "ev7100_h13.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7200.akb",
        entries: &[
            CgEntry {
                index: 670,
                layers: &["ev7200.akb"],
            },
            CgEntry {
                index: 671,
                layers: &["ev7200.akb", "ev7200_h01.akb"],
            },
            CgEntry {
                index: 672,
                layers: &["ev7200.akb", "ev7200_h02.akb"],
            },
            CgEntry {
                index: 673,
                layers: &["ev7200.akb", "ev7200_h03.akb"],
            },
            CgEntry {
                index: 674,
                layers: &["ev7200.akb", "ev7200_h04.akb"],
            },
            CgEntry {
                index: 675,
                layers: &["ev7201.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev6900.akb",
        entries: &[
            CgEntry {
                index: 732,
                layers: &["ev6900.akb"],
            },
            CgEntry {
                index: 733,
                layers: &["ev6901.akb"],
            },
            CgEntry {
                index: 734,
                layers: &["ev6901.akb", "ev6901_h11.akb"],
            },
            CgEntry {
                index: 735,
                layers: &["ev6901.akb", "ev6901_h11.akb", "ev6901_h01.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7400.akb",
        entries: &[
            CgEntry {
                index: 676,
                layers: &["ev7400.akb"],
            },
            CgEntry {
                index: 677,
                layers: &["ev7401.akb"],
            },
            CgEntry {
                index: 678,
                layers: &["ev7401.akb", "ev7400_h01.akb"],
            },
            CgEntry {
                index: 679,
                layers: &["ev7401.akb", "ev7400_h02.akb"],
            },
            CgEntry {
                index: 680,
                layers: &["ev7401.akb", "ev7400_h03.akb"],
            },
            CgEntry {
                index: 681,
                layers: &[
                    "ev7401.akb",
                    "ev7400_h03.akb",
                    "ev7400_h14.akb",
                    "ev7400_h25.akb",
                ],
            },
            CgEntry {
                index: 682,
                layers: &[
                    "ev7401.akb",
                    "ev7400_h06.akb",
                    "ev7400_h14.akb",
                    "ev7400_h28.akb",
                ],
            },
            CgEntry {
                index: 683,
                layers: &[
                    "ev7401.akb",
                    "ev7400_h06.akb",
                    "ev7400_h14.akb",
                    "ev7400_h25.akb",
                ],
            },
            CgEntry {
                index: 684,
                layers: &[
                    "ev7401.akb",
                    "ev7400_h07.akb",
                    "ev7400_h14.akb",
                    "ev7400_h25.akb",
                ],
            },
            CgEntry {
                index: 685,
                layers: &[
                    "ev7401.akb",
                    "ev7400_h02.akb",
                    "ev7400_h14.akb",
                    "ev7400_h25.akb",
                ],
            },
            CgEntry {
                index: 686,
                layers: &[
                    "ev7401.akb",
                    "ev7400_h09.akb",
                    "ev7400_h14.akb",
                    "ev7400_h28.akb",
                ],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7300.akb",
        entries: &[
            CgEntry {
                index: 687,
                layers: &["ev7300.akb"],
            },
            CgEntry {
                index: 688,
                layers: &["ev7300.akb", "ev7300_h01.akb"],
            },
            CgEntry {
                index: 689,
                layers: &["ev7302.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7600.akb",
        entries: &[
            CgEntry {
                index: 690,
                layers: &["ev7600.akb"],
            },
            CgEntry {
                index: 691,
                layers: &["ev7600.akb", "ev7600_h24.akb"],
            },
            CgEntry {
                index: 692,
                layers: &["ev7600.akb", "ev7600_h24.akb", "ev7600_h44.akb"],
            },
            CgEntry {
                index: 693,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h24.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                ],
            },
            CgEntry {
                index: 694,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h14.akb",
                    "ev7600_h24.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                ],
            },
            CgEntry {
                index: 695,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h14.akb",
                    "ev7600_h24.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 696,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h02.akb",
                    "ev7600_h14.akb",
                    "ev7600_h24.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 697,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h02.akb",
                    "ev7600_h14.akb",
                    "ev7600_h24.akb",
                    "ev7600_h31.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 698,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h02.akb",
                    "ev7600_h14.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 699,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h02.akb",
                    "ev7600_h14.akb",
                    "ev7600_h31.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 700,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h03.akb",
                    "ev7600_h13.akb",
                    "ev7600_h23.akb",
                    "ev7600_h33.akb",
                    "ev7600_h43.akb",
                    "ev7600_h53.akb",
                    "ev7600_h63.akb",
                ],
            },
            CgEntry {
                index: 701,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h02.akb",
                    "ev7600_h14.akb",
                    "ev7600_h33.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 702,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h14.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 703,
                layers: &[
                    "ev7600.akb",
                    "ev7600_h04.akb",
                    "ev7600_h14.akb",
                    "ev7600_h31.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 704,
                layers: &[
                    "ev7601.akb",
                    "ev7600_h04.akb",
                    "ev7600_h14.akb",
                    "ev7600_h24.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 705,
                layers: &[
                    "ev7603.akb",
                    "ev7600_h04.akb",
                    "ev7600_h14.akb",
                    "ev7600_h24.akb",
                    "ev7603_h05.akb",
                    "ev7600_h44.akb",
                    "ev7600_h54.akb",
                    "ev7600_h64.akb",
                ],
            },
            CgEntry {
                index: 706,
                layers: &[
                    "ev7602.akb",
                    "ev7600_h03.akb",
                    "ev7600_h13.akb",
                    "ev7600_h23.akb",
                    "ev7600_h33.akb",
                    "ev7600_h43.akb",
                    "ev7600_h53.akb",
                    "ev7600_h63.akb",
                ],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7800.akb",
        entries: &[
            CgEntry {
                index: 707,
                layers: &["ev7800.akb"],
            },
            CgEntry {
                index: 708,
                layers: &["ev7800.akb", "ev7802.akb"],
            },
            CgEntry {
                index: 709,
                layers: &["ev7800_h01.akb"],
            },
            CgEntry {
                index: 710,
                layers: &["ev7801.akb"],
            },
            CgEntry {
                index: 711,
                layers: &["ev7800_h01.akb", "ev7802_h01.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7700.akb",
        entries: &[
            CgEntry {
                index: 712,
                layers: &["ev7700.akb"],
            },
            CgEntry {
                index: 713,
                layers: &["ev7700.akb", "ev7700_h01.akb"],
            },
            CgEntry {
                index: 714,
                layers: &["ev7701.akb"],
            },
            CgEntry {
                index: 715,
                layers: &["ev7701.akb", "ev7701_h11.akb"],
            },
            CgEntry {
                index: 716,
                layers: &["ev7701.akb", "ev7701_h12.akb"],
            },
            CgEntry {
                index: 717,
                layers: &["ev7701.akb", "ev7701_h12.akb", "ev7701_h02.akb"],
            },
        ],
    },
    CgGroup {
        akb: "cg_ev7902.akb",
        entries: &[CgEntry {
            index: 731,
            layers: &["ev7900.akb"],
        }],
    },
    CgGroup {
        akb: "cg_ev8000.akb",
        entries: &[
            CgEntry {
                index: 718,
                layers: &["ev8000.akb"],
            },
            CgEntry {
                index: 719,
                layers: &["ev8000.akb", "ev8001_h11.akb"],
            },
            CgEntry {
                index: 720,
                layers: &["ev8000.akb", "ev8001_h01.akb", "ev8001_h11.akb"],
            },
            CgEntry {
                index: 721,
                layers: &["ev8001.akb"],
            },
            CgEntry {
                index: 722,
                layers: &["ev8001.akb", "ev8001_h01.akb"],
            },
            CgEntry {
                index: 723,
                layers: &["ev8001.akb", "ev8001_h01.akb", "ev8001_h11.akb"],
            },
            CgEntry {
                index: 724,
                layers: &["ev8001.akb", "ev8001_h21.akb"],
            },
            CgEntry {
                index: 725,
                layers: &["ev8001.akb", "ev8001_h22.akb"],
            },
            CgEntry {
                index: 726,
                layers: &[
                    "ev8001.akb",
                    "ev8001_h01.akb",
                    "ev8001_h11.akb",
                    "ev8001_h22.akb",
                ],
            },
            CgEntry {
                index: 727,
                layers: &["ev8001.akb", "ev8001_h11.akb", "ev8001_h22.akb"],
            },
            CgEntry {
                index: 728,
                layers: &["ev8004.akb"],
            },
            CgEntry {
                index: 729,
                layers: &["ev8003.akb"],
            },
            CgEntry {
                index: 730,
                layers: &["ev8005.akb"],
            },
        ],
    },
];

/// The music room's tracks, in list order (heard bits start at byte 3050).
pub static TRACKS: [&str; 39] = [
    "sinsou_01.wav",
    "sinsou_01_02.wav",
    "sinsou_02.wav",
    "sinsou_03.wav",
    "sinsou_04.wav",
    "sinsou_04_02.wav",
    "sinsou_05.wav",
    "sinsou_06.wav",
    "sinsou_07.wav",
    "sinsou_07_02.wav",
    "sinsou_08.wav",
    "sinsou_09.wav",
    "sinsou_10.wav",
    "sinsou_10_02.wav",
    "sinsou_11.wav",
    "sinsou_12.wav",
    "sinsou_13.wav",
    "sinsou_13_02.wav",
    "sinsou_13_03.wav",
    "sinsou_14.wav",
    "sinsou_15.wav",
    "sinsou_16.wav",
    "sinsou_17.wav",
    "sinsou_18.wav",
    "sinsou_19.wav",
    "sinsou_20.wav",
    "sinsou_20_02.wav",
    "sinsou_21.wav",
    "sinsou_22.wav",
    "sinsou_23.wav",
    "sinsou_23_02.wav",
    "sinsou_23_03.wav",
    "sinsou_24.wav",
    "sinsou_25.wav",
    "sinsou_26.wav",
    "sinsou_30.wav",
    "sinsou_27.wav",
    "sinsou_28.wav",
    "sinsou_29.wav",
];

/// The scenes of the scene mode: the byte that marks one as seen, in cell
/// order (three pages of four).
pub static SCENE_BYTES: [u16; 12] = [
    3101, 3102, 3103, 3104, 3105, 3106, 3107, 3108, 3109, 3110, 3111, 3112,
];

/// The endings of the ending list, in cell order: the byte that marks one as
/// seen (the title's cleared sheet wants all of 1002 to 1009).
pub static ENDING_BYTES: [u16; 8] = [1003, 1002, 1004, 1005, 1006, 1007, 1008, 1009];

/// The extras modes' unlock bytes: CG, scenes, music, ending list.
pub static MODE_BYTES: [u16; 4] = [3002, 3003, 3004, 3005];
