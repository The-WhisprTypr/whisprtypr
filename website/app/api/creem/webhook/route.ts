import { createHmac, timingSafeEqual } from "node:crypto";

/**
 * Creem calls this after a sale, a refund or a dispute. Creem itself e-mails the licence key and the
 * app asks Creem about it, so nothing here gives or takes access: it keeps a record in the logs.
 * CREEM_WEBHOOK_SECRET is the signing secret of the webhook, set in Vercel.
 */
export async function POST(request: Request) {
  const secret = process.env.CREEM_WEBHOOK_SECRET;
  if (!secret) return new Response("Not set up", { status: 503 });

  const body = await request.text();
  const sent = Buffer.from(request.headers.get("creem-signature") ?? "");
  const ours = Buffer.from(createHmac("sha256", secret).update(body).digest("hex"));
  if (sent.length !== ours.length || !timingSafeEqual(sent, ours)) return new Response("Bad signature", { status: 401 });

  try {
    const { id, eventType, object } = JSON.parse(body);
    // No names or e-mail addresses: those stay in Creem.
    console.log(JSON.stringify({ creem: eventType, event: id, object: object?.id }));
  } catch {
    return new Response("Not JSON", { status: 400 });
  }
  return new Response("OK");
}
