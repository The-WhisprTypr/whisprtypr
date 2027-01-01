import { A } from "@/components/link";
import { Head } from "@/components/page";
export const metadata = { title: "Page not found" };
export default function NotFound() {
  return <main className="lost"><Head middle title="Nothing was said here" lead="This page doesn&rsquo;t exist, or it moved."><div className="act"><A className="btn" href="/">Go to the start</A><A className="btn quiet" href="/help">Open help</A></div></Head></main>;
}
