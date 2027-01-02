/**
 * The desktop app sends two things here: anonymous usage numbers, once the user has said yes, and
 * feedback. They are passed on to the database in db/app.sql. The app knows only this address, so
 * the storage can change without a new version of the app.
 *
 * APP_DB_URL is the address of the Supabase project and APP_DB_KEY its publishable key.
 */
const MAX_BYTES = 20_000;
const UUID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;

type Body = Record<string, unknown>;
const text = (value: unknown, max: number): value is string => typeof value === "string" && value.length <= max;

/** What each message has to look like, and the function in the database that takes it. */
const KINDS: Record<string, (body: Body) => [string, Body] | null> = {
  ping: (b) =>
    text(b.id, 36) && UUID.test(b.id) && text(b.version, 20) && text(b.os, 20) && text(b.model, 60) &&
    ["free", "trial", "pro"].includes(b.plan as string) && typeof b.used === "boolean" && typeof b.activated === "boolean" &&
    Array.isArray(b.features) && b.features.length <= 20 && b.features.every((f) => text(f, 30))
      ? ["app_ping", { ping: { id: b.id, version: b.version, os: b.os, model: b.model, plan: b.plan, used: b.used, activated: b.activated, features: b.features } }]
      : null,
  forget: (b) => (text(b.id, 36) && UUID.test(b.id) ? ["app_forget", { install: b.id }] : null),
  feedback: (b) =>
    text(b.kind, 20) && text(b.message, 8000) && text(b.version, 20) && text(b.os, 20) &&
    (b.email == null || text(b.email, 200)) && (b.rating == null || [1, 2, 3, 4, 5].includes(b.rating as number)) &&
    (b.message.trim() !== "" || b.rating != null)
      ? ["app_feedback", { feedback: { kind: b.kind, rating: b.rating ?? null, message: b.message, email: b.email ?? null, version: b.version, os: b.os } }]
      : null,
};

export async function POST(request: Request, { params }: { params: Promise<{ what: string }> }) {
  const { what } = await params;
  if (!Object.hasOwn(KINDS, what)) return new Response("Not found", { status: 404 });
  const { APP_DB_URL: url, APP_DB_KEY: key } = process.env;
  if (!url || !key) return new Response("Not set up", { status: 503 });

  const raw = await request.text();
  if (raw.length > MAX_BYTES) return new Response("Too long", { status: 413 });
  let call: [string, Body] | null = null;
  try {
    const body: unknown = JSON.parse(raw);
    if (body && typeof body === "object" && !Array.isArray(body)) call = KINDS[what](body as Body);
  } catch {
    // Answered below.
  }
  if (!call) return new Response("Not understood", { status: 400 });

  const [name, args] = call;
  const answer = await fetch(`${url}/rest/v1/rpc/${name}`, {
    method: "POST",
    headers: { "content-type": "application/json", apikey: key },
    body: JSON.stringify(args),
    signal: AbortSignal.timeout(10_000),
  }).catch(() => null);
  if (!answer?.ok) {
    // Never the message itself: it may hold an address.
    console.error(JSON.stringify({ app: what, database: answer?.status ?? "no answer" }));
    return new Response("Not saved", { status: 502 });
  }
  return new Response(null, { status: 204 });
}
