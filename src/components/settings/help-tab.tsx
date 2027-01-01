import { FeedbackDialog } from "@/components/feedback-dialog";
import { Btn, Row, Section } from "@/components/page";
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
      <Section title="Answers" action={<Btn kind="quiet" onClick={() => openUrl(site)}>All help pages</Btn>}>
        {ANSWERS.map(([title, text, url]) => (
          <Row key={title} title={title} text={text}><Btn onClick={() => openUrl(url)}>Read</Btn></Row>
        ))}
      </Section>
      <Section title="Ask us">
        <Row title="Send a message" text="A question, an idea or something that annoys you"><Btn onClick={() => setWriting(true)}>Write</Btn></Row>
        <Row title="Report a bug" text="Opens GitHub, where you can follow it"><Btn onClick={() => openUrl("https://github.com/The-WhisprTypr/whisprtypr/issues/new?template=bug_report.yml")}>Report</Btn></Row>
      </Section>
      <FeedbackDialog open={writing} onOpenChange={setWriting} />
    </>
  );
}
