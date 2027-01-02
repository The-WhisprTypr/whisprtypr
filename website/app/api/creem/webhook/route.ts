import { createHmac, timingSafeEqual } from "node:crypto";

/** Messages from the shop that sells the licences. Only signed ones count, and no personal data is kept. */
export async function POST(request: Request) {
  const secret = process.env.CREEM_WEBHOOK_SECRET;
  if (!secret) return new Response("Not set up", { status: 503 });

  const body = await request.text();
  const sent = Buffer.from(request.headers.get("creem-signature") ?? "");
  const ours = Buffer.from(createHmac("sha256", secret).update(body).digest("hex"));
  if (sent.length !== ours.length || !timingSafeEqual(sent, ours)) return new Response("Bad signature", { status: 401 });

  try {
    const { id, eventType, object } = JSON.parse(body);
    // Never names or e-mail addresses.
    console.log(JSON.stringify({ creem: eventType, event: id, object: object?.id }));
  } catch {
    return new Response("Not JSON", { status: 400 });
  }
  return new Response("OK");
}
