import { Card, PageHeader } from "../components/Ui";
import { Icon, type IconName } from "../components/Icon";

interface Step {
  index: string;
  title: string;
  desc: string;
  icon: IconName;
}

const STEPS: Step[] = [
  { index: "01", title: "一键部署", desc: "点右上角「一键部署」，等六个阶段跑完。", icon: "deploy" },
  { index: "02", title: "选引擎（可跳过）", desc: "去「输入引擎」，推荐 Fcitx 5（皮肤只有它才生效）。", icon: "engine" },
  { index: "03", title: "调拼音", desc: "「拼音与词库」里开模糊音、联想，改完自动生效。", icon: "pinyin" },
  { index: "04", title: "挑皮肤", desc: "「皮肤外观」点一个喜欢的，候选窗立刻换装。", icon: "skin" },
  { index: "05", title: "开始打字", desc: "Ctrl+Space 切换输入法，直接打拼音。", icon: "keyboard" },
];

export function TutorialPage() {
  return (
    <div className="page">
      <PageHeader
        overline="GUIDE · 使用教程"
        title="使用教程"
        subtitle="五步上手，没有废话。"
      />
      <Card>
        <ol className="tutorial-steps">
          {STEPS.map((step) => (
            <li key={step.index} className="tutorial-step">
              <span className="tutorial-step-dot">
                <Icon name={step.icon} size={18} />
              </span>
              <span className="tutorial-step-index mono">{step.index}</span>
              <div className="tutorial-step-body">
                <div className="tutorial-step-title">{step.title}</div>
                <p className="tutorial-step-desc">{step.desc}</p>
              </div>
            </li>
          ))}
        </ol>
      </Card>
    </div>
  );
}
