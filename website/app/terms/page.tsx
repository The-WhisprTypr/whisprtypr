import { Legal } from "@/components/legal";
import { page } from "@/lib/content";
import { meta } from "@/lib/meta";

const p = page("legal", "terms")!;
export const metadata = meta("/terms");
export default function Page() { return <Legal p={p} />; }
