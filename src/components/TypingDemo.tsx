import { useMemo, useRef, useState, type KeyboardEvent } from "react";
import { cx } from "../lib/format";
import { useSystemDark } from "../lib/useSystemDark";
import type { FuzzySettings, Settings, ThemePreset, ThemeTokens } from "../types";
import { CandidatePanel } from "./CandidatePanel";
import { Icon } from "./Icon";

const DICT: Record<string, string[]> = {
  ni: ["你", "泥", "拟", "逆", "妮", "呢", "腻", "匿"],
  li: ["里", "理", "力", "立", "利", "礼", "丽", "历"],
  hao: ["好", "号", "豪", "浩", "耗", "毫", "昊", "皓"],
  wo: ["我", "握", "卧", "窝", "沃", "蜗", "斡"],
  men: ["们", "门", "闷", "盟", "焖"],
  zhong: ["中", "重", "种", "众", "忠", "钟", "终", "肿"],
  zong: ["总", "宗", "纵", "粽", "踪", "综"],
  guo: ["国", "果", "过", "锅", "郭", "裹", "椁"],
  ren: ["人", "仁", "认", "忍", "任", "刃", "韧"],
  min: ["民", "敏", "闽", "皿", "悯", "泯"],
  shi: ["是", "事", "时", "市", "史", "使", "世", "师", "十", "实", "式"],
  si: ["四", "思", "死", "司", "私", "丝", "寺"],
  jian: ["间", "见", "建", "件", "简", "检", "健", "渐"],
  zi: ["字", "自", "子", "资", "紫", "仔", "梓"],
  zhi: ["知", "只", "之", "直", "指", "纸", "志", "制", "质"],
  ji: ["机", "几", "记", "计", "级", "基", "即", "鸡"],
  shu: ["书", "数", "树", "术", "束", "输", "属"],
  ru: ["入", "如", "乳", "辱", "儒", "茹"],
  fa: ["发", "法", "罚", "阀", "乏", "珐"],
  hua: ["花", "话", "画", "化", "华", "划", "滑"],
  lv: ["旅", "绿", "律", "虑", "履", "滤"],
  xing: ["行", "性", "星", "醒", "兴", "姓", "形"],
  xin: ["新", "心", "信", "欣", "辛", "芯", "薪"],
  tian: ["天", "田", "甜", "添", "填", "恬"],
  di: ["地", "的", "第", "低", "底", "帝", "弟"],
  qiu: ["秋", "求", "球", "丘", "邱", "囚"],
  yue: ["月", "越", "乐", "约", "阅", "悦"],
  feng: ["风", "封", "峰", "丰", "疯", "锋"],
  jing: ["景", "静", "经", "京", "精", "境", "镜", "警"],
  wen: ["文", "问", "闻", "温", "稳", "纹"],
  shuo: ["说", "硕", "朔", "烁"],
  hui: ["会", "回", "汇", "灰", "辉", "慧", "惠"],
  yin: ["音", "因", "引", "印", "银", "饮", "隐"],
  ping: ["平", "评", "凭", "瓶", "屏", "苹"],
  ying: ["应", "英", "影", "硬", "营", "迎", "映"],
  dian: ["点", "电", "店", "典", "殿", "垫"],
  hua2: [],
  jia: ["家", "加", "假", "价", "佳", "架"],
  chang: ["长", "常", "场", "唱", "厂", "尝"],
  cang: ["藏", "仓", "苍", "舱"],
  zhang: ["张", "章", "掌", "涨", "丈", "帐"],
  zang: ["脏", "葬", "藏", "赃"],
  nan: ["难", "南", "男", "楠"],
  lan: ["蓝", "兰", "篮", "栏", "懒", "览"],
  nian: ["年", "念", "粘", "捻"],
  liang: ["两", "量", "亮", "良", "凉", "粮"],
  nian2: [],
  ran: ["然", "染", "燃", "冉"],
  rang: ["让", "嚷", "壤", "攘"],
  fen: ["分", "份", "粉", "芬", "奋", "愤"],
  feng2: [],
  heng: ["横", "恒", "衡", "哼"],
  hen: ["很", "恨", "狠", "痕"],
  jin: ["今", "进", "近", "金", "紧", "尽", "禁"],
};

const PHRASES: Record<string, string[]> = {
  nihao: ["你好", "你号", "拟好"],
  zhongguo: ["中国", "中国话", "种果"],
  shijian: ["时间", "事件", "实践", "世间", "试建"],
  women: ["我们", "我门"],
  renmin: ["人民", "人名", "认命"],
  zhongwen: ["中文", "中问"],
  shuru: ["输入", "数入"],
  shurufa: ["输入法"],
  pinyin: ["拼音", "品饮"],
  zidian: ["字典", "字电"],
  shijie: ["世界", "时节", "视界"],
  fengjing: ["风景", "烽警"],
  yueguang: ["月光", "越光"],
  tianqi: ["天气", "田七"],
  jisuanji: ["计算机"],
  shuben: ["书本", "叔本"],
  menkou: ["门口"],
  haoma: ["号码", "好吗"],
  zhongguoren: ["中国人"],
  ni: ["你", "泥", "拟", "逆", "妮"],
  hao: ["好", "号", "豪", "浩", "耗"],
  jian: ["间", "见", "建", "件", "简"],
  kan: ["看", "刊", "砍", "堪"],
  kanjian: ["看见", "砍价"],
  zaijian: ["再见"],
  zaoshang: ["早上"],
  wanshang: ["晚上"],
};

const ASSOC: Record<string, string[]> = {
  你好: ["世界", "吗", "呀", "朋友", "欢迎"],
  你: ["好", "们", "的"],
  好: ["的", "呀", "吗", "久不见"],
  中国: ["人", "文化", "梦", "话", "政府"],
  中: ["国", "文", "心", "午"],
  国: ["家", "内", "际", "庆"],
  我们: ["一起", "都", "的", "可以", "已经"],
  我: ["们", "的", "想", "是"],
  时间: ["过得真快", "不早了", "线", "表"],
  时: ["间", "候", "光", "代"],
  人民: ["群众", "币", "大会堂", "日报"],
  人: ["们", "民", "生", "类"],
  民: ["族", "众", "主", "生"],
  中文: ["输入", "系统", "版", "字"],
  输入: ["法", "框", "内容"],
  输入法: ["引擎", "皮肤", "设置"],
  拼音: ["输入法", "全拼", "方案"],
  字典: ["里", "查询", "顺序"],
  世界: ["上", "各地", "和平", "杯"],
  风景: ["很", "如画", "区", "线"],
  天气: ["不错", "预报", "晴朗"],
  看见: ["了", "你", "什么"],
  再见: ["了", "一见"],
  早上: ["好", "起床", "的"],
  晚上: ["好", "见", "加班"],
  书: ["法", "籍", "店", "写"],
  风: ["景", "格", "雨", "云"],
  月: ["亮", "光", "色", "份"],
  天: ["气", "空", "下", "气预报"],
  字: ["典", "体", "词", "幕"],
  机: ["会", "器", "器人", "构"],
  家: ["庭", "乡", "人", "园"],
  门: ["口", "前", "外", "窗"],
  花: ["开", "园", "朵", "香"],
  话: ["题", "说", "语", "筒"],
  文: ["字", "化", "章", "件"],
  心: ["情", "里", "想", "愿"],
  新: ["年", "闻", "鲜", "春"],
  年: ["轻", "龄", "度", "纪"],
};

const TRAD_PAIRS =
  "国國们們时時间間见見书書风風语語汉漢学學这這么麼来來说說会會对對过過还還发發后後门門问問开開关關长長乐樂乡鄉云雲亲親从從众眾优優儿兒军軍农農决決几幾办辦务務动動区區医醫华華单單卫衛历歷双雙变變号號吗嗎听聽员員响響图圖团團场場坏壞声聲处處备備复復头頭妈媽实實宝寶宫宮宽寬将將层層岁歲带帶帮幫广廣应應张張强強归歸当當录錄忆憶态態总總恶惡战戰户戶护護报報换換据據数數无無旧舊显顯术術机機权權条條极極构構标標样樣树樹梦夢检檢欢歡气氣没沒满滿点點爷爺独獨猫貓现現电電画畫疗療盐鹽盘盤着著码碼确確礼禮离離种種积積称稱稳穩穷窮笔筆简簡类類紧緊红紅约約级級纪紀纯純纸紙线線练練组組细細织織终終经經结結给給绝絕统統继繼绿綠维維编編缘緣缩縮网網罗羅习習联聯职職脑腦脸臉艺藝节節药藥蓝藍虑慮虽雖装裝补補观觀规規视視觉覺计計订訂认認让讓训訓议議记記讲講许許论論设設访訪证證评評识識诉訴词詞译譯试試诗詩诚誠话話该該详詳误誤请請读讀课課谁誰调調谈談谢謝贝貝负負财財责責贤賢败敗车車转轉轮輪软軟轻輕载載较較输輸辞辭边邊达達运運进進远遠连連选選邮郵邻鄰里裡针針钟鐘钢鋼钱錢铁鐵银銀错錯锦錦锅鍋键鍵闹鬧闻聞阅閱队隊阳陽阴陰阵陣际際陆陸陈陳险險随隨难難静靜页頁顶頂项項顺順须須顾顧预預领領题題颜顏飞飛饭飯饮飲馆館马馬验驗骑騎鱼魚鸟鳥鸡雞鸣鳴黄黃齐齊龄齡龙龍";

const TRAD_MAP: Record<string, string> = (() => {
  const map: Record<string, string> = {};
  for (let i = 0; i + 1 < TRAD_PAIRS.length; i += 2) {
    map[TRAD_PAIRS[i]] = TRAD_PAIRS[i + 1];
  }
  return map;
})();

function toDisplay(text: string, simplified: boolean): string {
  if (simplified) return text;
  return [...text].map((ch) => TRAD_MAP[ch] ?? ch).join("");
}

function fuzzyVariants(py: string, fuzzy: FuzzySettings): string[] {
  const out: string[] = [py];
  const add = (v: string) => {
    if (v && !out.includes(v)) out.push(v);
  };
  if (fuzzy.zhZ) {
    if (/^(zh|ch|sh)/.test(py)) add(py[0] + py.slice(2));
    else if (/^[zcs]/.test(py)) add(`${py[0]}h${py.slice(1)}`);
  }
  if (fuzzy.nL) {
    if (py.startsWith("n")) add(`l${py.slice(1)}`);
    if (py.startsWith("l")) add(`n${py.slice(1)}`);
  }
  if (fuzzy.fH) {
    if (py.startsWith("f")) add(`h${py.slice(1)}`);
    if (py.startsWith("h")) add(`f${py.slice(1)}`);
  }
  if (fuzzy.rL && py.startsWith("r")) add(`l${py.slice(1)}`);
  if (fuzzy.anAng) {
    if (py.endsWith("ang")) add(py.slice(0, -1));
    else if (py.endsWith("an")) add(`${py}g`);
  }
  if (fuzzy.enEng) {
    if (py.endsWith("eng")) add(py.slice(0, -1));
    else if (py.endsWith("en")) add(`${py}g`);
  }
  if (fuzzy.inIng) {
    if (py.endsWith("ing")) add(py.slice(0, -1));
    else if (py.endsWith("in")) add(`${py}g`);
  }
  if (fuzzy.ianIang) {
    if (py.endsWith("iang")) add(py.slice(0, -1));
    else if (py.endsWith("ian")) add(`${py}g`);
  }
  if (fuzzy.uanUang) {
    if (py.endsWith("uang")) add(py.slice(0, -1));
    else if (py.endsWith("uan")) add(`${py}g`);
  }
  return out;
}

function lookup(raw: string, fuzzy: FuzzySettings): string[] {
  const buffer = raw.toLowerCase().replace(/[^a-z]/g, "");
  if (!buffer) return [];
  const results: string[] = [];
  const push = (word: string) => {
    if (word && !results.includes(word)) results.push(word);
  };
  for (const variant of fuzzyVariants(buffer, fuzzy)) {
    (PHRASES[variant] ?? []).forEach(push);
    (DICT[variant] ?? []).forEach(push);
  }
  return results;
}

interface TypingDemoProps {
  settings: Settings;
  themes: ThemePreset[];
}

const SAMPLES = [
  { label: "nihao", hint: "你好" },
  { label: "zhongguo", hint: "中国" },
  { label: "shijian", hint: "时间" },
  { label: "women", hint: "我们" },
];

export function TypingDemo({ settings, themes }: TypingDemoProps) {
  const systemDark = useSystemDark();
  const [buffer, setBuffer] = useState("");
  const [committed, setCommitted] = useState("");
  const [lastWord, setLastWord] = useState<string | null>(null);
  const [page, setPage] = useState(0);
  const [focused, setFocused] = useState(false);
  const inputRef = useRef<HTMLDivElement>(null);

  const skin = settings.skin;
  const activeThemeId =
    skin.followSystemDark && systemDark ? skin.darkPreset : skin.preset;
  const theme = themes.find((t) => t.id === activeThemeId) ?? themes[0];
  const tokens: ThemeTokens = theme?.tokens ?? {
    background: "#FFFDF8",
    surface: "#F6F0E6",
    text: "#26231E",
    muted: "#8A8175",
    accent: "#C15B3F",
    highlightBg: "#F6E2D7",
    highlightText: "#A8432B",
    border: "#E5DACB",
    preedit: "#B0533A",
    page: "#A39A8C",
    shadow: "rgba(41, 31, 20, 0.16)",
    ibusScheme: "azure",
  };

  const pageSize = Math.min(9, Math.max(3, settings.pageSize));
  const allCandidates = useMemo(
    () => lookup(buffer, settings.fuzzy).map((word) => toDisplay(word, settings.simplified)),
    [buffer, settings.fuzzy, settings.simplified],
  );
  const pages = Math.max(1, Math.ceil(allCandidates.length / pageSize));
  const safePage = Math.min(page, pages - 1);
  const pageCandidates = allCandidates.slice(safePage * pageSize, (safePage + 1) * pageSize);

  const assocWords = useMemo(() => {
    if (!settings.prediction || !lastWord || buffer) return [];
    const source = ASSOC[lastWord] ?? ASSOC[lastWord.slice(-1)] ?? [];
    return source.slice(0, Math.min(settings.predictMax, 5)).map((w) => toDisplay(w, settings.simplified));
  }, [lastWord, buffer, settings.prediction, settings.predictMax, settings.simplified]);

  const pick = (candidate: string) => {
    setCommitted((prev) => prev + candidate);
    setLastWord(candidate);
    setBuffer("");
    setPage(0);
    inputRef.current?.focus();
  };

  const pickAssoc = (word: string) => {
    setCommitted((prev) => prev + word);
    setLastWord(word);
    setBuffer("");
    setPage(0);
    inputRef.current?.focus();
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const key = event.key;
    if (key.length === 1 && /[a-z]/i.test(key)) {
      event.preventDefault();
      setBuffer((prev) => (prev + key.toLowerCase()).slice(0, 48));
      setLastWord(null);
      setPage(0);
      return;
    }
    if (key === "Backspace") {
      event.preventDefault();
      if (buffer) {
        setBuffer((prev) => prev.slice(0, -1));
        setPage(0);
      } else if (committed) {
        setCommitted((prev) => [...prev].slice(0, -1).join(""));
        setLastWord(null);
      }
      return;
    }
    if (key === "Escape") {
      event.preventDefault();
      setBuffer("");
      setPage(0);
      setLastWord(null);
      return;
    }
    if (key === " " || key === "Enter") {
      event.preventDefault();
      if (pageCandidates.length > 0) pick(pageCandidates[0]);
      return;
    }
    if (key === "ArrowRight" || key === "=" || key === "PageDown") {
      event.preventDefault();
      setPage((p) => Math.min(pages - 1, p + 1));
      return;
    }
    if (key === "ArrowLeft" || key === "-" || key === "PageUp") {
      event.preventDefault();
      setPage((p) => Math.max(0, p - 1));
      return;
    }
    if (/^[1-9]$/.test(key)) {
      const idx = Number(key) - 1;
      if (idx < pageCandidates.length) {
        event.preventDefault();
        pick(pageCandidates[idx]);
      }
    }
  };

  const displayCommitted = toDisplay(committed, settings.simplified);
  const preeditDisplay = buffer;

  const loadSample = (sample: string) => {
    setBuffer(sample);
    setPage(0);
    setLastWord(null);
    inputRef.current?.focus();
  };

  const resetAll = () => {
    setBuffer("");
    setCommitted("");
    setLastWord(null);
    setPage(0);
    inputRef.current?.focus();
  };

  const pageLabel =
    allCandidates.length === 0
      ? "等待输入"
      : pages > 1
        ? `第 ${safePage + 1}/${pages} 页`
        : `第 1 页 · 共 ${allCandidates.length} 项`;

  return (
    <div className="typing-demo">
      <div className="typing-toolbar">
        <div className="typing-toolbar-title">
          <Icon name="keyboard" size={16} />
          <span>打字练习</span>
          <span className="typing-toolbar-sub">真实的 Rime 全拼手感预览</span>
        </div>
        <div className="typing-toolbar-actions">
          {SAMPLES.map((sample) => (
            <button
              key={sample.label}
              type="button"
              className="sample-chip mono"
              title={`输入 ${sample.label}`}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => loadSample(sample.label)}
            >
              {sample.label}
              <span>{sample.hint}</span>
            </button>
          ))}
          <button
            type="button"
            className="icon-ghost"
            title="清空练习内容"
            aria-label="清空练习内容"
            onMouseDown={(event) => event.preventDefault()}
            onClick={resetAll}
          >
            <Icon name="trash" size={15} />
          </button>
        </div>
      </div>

      <div
        ref={inputRef}
        className={cx("typing-sheet", focused && "is-focused")}
        role="textbox"
        aria-label="打字练习输入区"
        aria-multiline
        tabIndex={0}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        onKeyDown={onKeyDown}
      >
        <div className="typing-sheet-meta">
          <span className="mono">NOTE · 01</span>
          <span>点击下方空白处，直接用拼音输入</span>
        </div>
        <div className="typing-sheet-text">
          {displayCommitted ? (
            <span className="typing-committed">{displayCommitted}</span>
          ) : (
            <span className="typing-placeholder">
              在这里输入拼音试试看 —— 例如敲下 n i h a o，再按空格上屏。
            </span>
          )}
          {focused && !buffer ? <span className="typing-caret" aria-hidden="true" /> : null}
        </div>
        <div className="typing-sheet-foot">
          <span>
            <Icon name="sparkles" size={12} /> {settings.prediction ? "联想已开启" : "联想已关闭"}
          </span>
          <span>
            <Icon name="layers" size={12} /> {skin.layout === "vertical" ? "纵向候选" : "横向候选"}
          </span>
          <span>
            <Icon name="skin" size={12} /> {theme ? `皮肤「${theme.name}」` : "默认皮肤"}
          </span>
        </div>
      </div>

      <div className="typing-candidate-zone">
        <CandidatePanel
          tokens={tokens}
          preedit={preeditDisplay}
          candidates={pageCandidates}
          layout={skin.layout}
          fontFamily={skin.fontFamily}
          fontSize={skin.fontSize}
          inlinePreedit={skin.inlinePreedit}
          preeditStyle={skin.preeditStyle}
          cornerRadius={skin.cornerRadius}
          shadow={skin.shadow}
          onPick={(index) => {
            const candidate = pageCandidates[index];
            if (candidate) pick(candidate);
          }}
          assoc={assocWords}
          onPickAssoc={pickAssoc}
          pageLabel={pageLabel}
          emptyHint={
            assocWords.length > 0
              ? undefined
              : "点击上方练习区，输入拼音后这里会出现候选词"
          }
        />
        <p className="typing-help">
          <span>
            <kbd className="kbd">空格</kbd> / <kbd className="kbd">回车</kbd> 选首项
          </span>
          <span>
            <kbd className="kbd">1</kbd>–<kbd className="kbd">9</kbd> 选词
          </span>
          <span>
            <kbd className="kbd">←</kbd> <kbd className="kbd">→</kbd> 翻页
          </span>
          <span>
            <kbd className="kbd">Esc</kbd> 清空预编辑
          </span>
        </p>
      </div>
    </div>
  );
}
