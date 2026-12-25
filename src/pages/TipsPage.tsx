import { Card, PageHeader } from "../components/Ui";
import { Icon, type IconName } from "../components/Icon";

interface Tip {
  icon: IconName;
  text: string;
}

const TIPS: Tip[] = [
  { icon: "refresh", text: "修改后不生效，果断重启。" },
  { icon: "skin", text: "建议使用 Fcitx 5 输入引擎，皮肤才生效。" },
  { icon: "star", text: "不喜勿喷，高抬贵手，顺手 star。" },
];

export function TipsPage() {
  return (
    <div className="page">
      <PageHeader
        overline="TIPS · 温馨提示"
        title="温馨提示"
        subtitle="几句掏心窝的话。"
      />
      <Card>
        <div className="tips-list">
          {TIPS.map((tip) => (
            <div key={tip.text} className="tip-row">
              <span className="tip-icon">
                <Icon name={tip.icon} size={20} />
              </span>
              <span className="tip-text">{tip.text}</span>
            </div>
          ))}
        </div>
      </Card>
    </div>
  );
}
