import { Legal } from "@/components/legal";
import { page } from "@/lib/content";
import { meta } from "@/lib/meta";

const p = page("legal", "refund-policy")!;
export const metadata = meta("/refund-policy");
export default function Page() { return <Legal p={p} />; }
