// Tells Bing, Yandex and others (not Google) that pages are new or changed. Run once after each release of the site: npm run indexnow
const key = "964a7239504eb936b185f4f12a32fd24"; // the file public/<key>.txt proves that the site is ours; it is not a secret
const map = await fetch("https://www.whisprtypr.app/sitemap.xml").then((r) => r.text());
const urlList = [...map.matchAll(/<loc>([^<]*)<\/loc>/g)].map((m) => m[1]);
const res = await fetch("https://api.indexnow.org/indexnow", { method: "POST", headers: { "Content-Type": "application/json; charset=utf-8" }, body: JSON.stringify({ host: "www.whisprtypr.app", key, urlList }) });
console.log(`${urlList.length} addresses sent, answer ${res.status}`);
