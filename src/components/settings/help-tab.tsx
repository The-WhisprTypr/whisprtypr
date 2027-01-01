import { FeedbackDialog } from "@/components/feedback-dialog";
import { Btn, Hero, Row, Section } from "@/components/page";
import { openUrl } from "@/lib/utils";
import { useState } from "react";

const site = "https://www.whisprtypr.app/help";
const ANSWERS = [
  ["Nothing is typed", "Permissions, the cursor and the microphone", `${site}/nothing-is-typed`],
  ["It writes the wrong words", "Models, the microphone and your word list", `${site}/wrong-words`],
  ["Which model should I take?", "By language and by computer", `${site}/choose-a-model`],
  ["What can I say to press keys?", "All voice commands", `${site}/voice-commands`],
] as const;

export function HelpTab() {
  const [writing, setWriting] = useState(false);
  return (
    <>
      <Hero title="What can we help with?" text="A question, an idea or something that annoys you.">
        <div className="flex flex-wrap gap-2">
          <Btn kind="main" className="h-10 px-5 text-[14px]" onClick={() => setWriting(true)}>Write to us</Btn>
          <Btn className="h-10 px-5 text-[14px]" onClick={() => openUrl("https://github.com/The-WhisprTypr/whisprtypr/issues/new?template=bug_report.yml")}>Report a bug on GitHub</Btn>
        </div>
      </Hero>
      <Section title="Answers" action={<Btn kind="quiet" onClick={() => openUrl(site)}>All help pages</Btn>}>
        {ANSWERS.map(([title, text, url]) => (
          <Row key={title} title={title} text={text}><Btn onClick={() => openUrl(url)}>Read</Btn></Row>
        ))}
      </Section>
      <FeedbackDialog open={writing} onOpenChange={setWriting} />
    </>
  );
}
