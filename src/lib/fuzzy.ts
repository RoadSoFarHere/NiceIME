import type { FuzzyKey, FuzzySettings } from "../types";

export interface FuzzyOption {
  key: FuzzyKey;
  id: string;
  label: string;
  group: string;
  example: string;
  description: string;
}

export const FUZZY_OPTIONS: FuzzyOption[] = [
  {
    key: "zhZ",
    id: "zh_z",
    label: "zh ↔ z · ch ↔ c · sh ↔ s",
    group: "平翘舌",
    example: "知道 / 资道 · 吃饭 / 词饭 · 诗歌 / 思歌",
    description: "不区分平舌音与翘舌音，南方口音最常用的一组。",
  },
  {
    key: "nL",
    id: "n_l",
    label: "n ↔ l",
    group: "鼻边音",
    example: "你好 / 里好 · 牛奶 / 流奶",
    description: "不区分鼻音 n 与边音 l。",
  },
  {
    key: "fH",
    id: "f_h",
    label: "f ↔ h",
    group: "唇喉音",
    example: "湖南 / 福南 · 飞机 / 灰机",
    description: "不区分唇齿音 f 与舌根音 h。",
  },
  {
    key: "rL",
    id: "r_l",
    label: "r → l",
    group: "翘舌浊擦",
    example: "热水 / 乐水 · 仍然 / 仍蓝",
    description: "把翘舌浊擦音 r 当作边音 l。",
  },
  {
    key: "anAng",
    id: "an_ang",
    label: "an ↔ ang",
    group: "前鼻音",
    example: "安全 / 昂全 · 蓝天 / 兰天",
    description: "不区分前鼻音 an 与后鼻音 ang。",
  },
  {
    key: "enEng",
    id: "en_eng",
    label: "en ↔ eng",
    group: "前鼻音",
    example: "陈旧 / 成就 · 认真 / 认争",
    description: "不区分前鼻音 en 与后鼻音 eng。",
  },
  {
    key: "inIng",
    id: "in_ing",
    label: "in ↔ ing",
    group: "前鼻音",
    example: "新星 / 星新 · 金鱼 / 鲸鱼",
    description: "不区分前鼻音 in 与后鼻音 ing。",
  },
  {
    key: "ianIang",
    id: "ian_iang",
    label: "ian ↔ iang",
    group: "前鼻音",
    example: "时间 / 时江 · 见面 / 江面",
    description: "不区分韵母 ian 与 iang。",
  },
  {
    key: "uanUang",
    id: "uan_uang",
    label: "uan ↔ uang",
    group: "前鼻音",
    example: "关心 / 光心 · 传统 / 船统",
    description: "不区分韵母 uan 与 uang。",
  },
];

export function emptyFuzzy(): FuzzySettings {
  return {
    zhZ: false,
    nL: false,
    fH: false,
    rL: false,
    anAng: false,
    enEng: false,
    inIng: false,
    ianIang: false,
    uanUang: false,
  };
}

export function fuzzyFromPreset(preset: string): FuzzySettings {
  const f = emptyFuzzy();
  if (preset === "lite") {
    f.zhZ = true;
    f.nL = true;
    f.enEng = true;
    f.inIng = true;
  } else if (preset === "common") {
    f.zhZ = true;
    f.nL = true;
    f.fH = true;
    f.rL = true;
    f.anAng = true;
    f.enEng = true;
    f.inIng = true;
  } else if (preset === "full") {
    for (const option of FUZZY_OPTIONS) f[option.key] = true;
  }
  return f;
}

export const FUZZY_PRESETS: Array<{ id: string; name: string; desc: string }> = [
  { id: "none", name: "不启用", desc: "标准全拼，不合并任何声母韵母" },
  { id: "lite", name: "轻度", desc: "平翘舌、n/l、en/eng、in/ing" },
  { id: "common", name: "常用", desc: "在轻度基础上加入 f/h、r/l、an/ang" },
  { id: "full", name: "完整", desc: "启用全部九组模糊音规则" },
  { id: "custom", name: "自定义", desc: "自由勾选任意组合" },
];

export function sameFuzzy(a: FuzzySettings, b: FuzzySettings): boolean {
  return FUZZY_OPTIONS.every((option) => a[option.key] === b[option.key]);
}

export function matchingFuzzyPreset(fuzzy: FuzzySettings): string {
  for (const preset of ["full", "common", "lite", "none"]) {
    if (sameFuzzy(fuzzy, fuzzyFromPreset(preset))) return preset;
  }
  return "custom";
}

export function countFuzzy(fuzzy: FuzzySettings): number {
  return FUZZY_OPTIONS.filter((option) => fuzzy[option.key]).length;
}
