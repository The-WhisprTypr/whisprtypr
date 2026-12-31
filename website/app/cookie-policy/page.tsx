import { Legal } from "@/components/legal";
import { page } from "@/lib/content";
import { meta } from "@/lib/meta";

const p = page("legal", "cookie-policy")!;
export const metadata = meta("/cookie-policy");
export default function Page() { return <Legal p={p} />; }
