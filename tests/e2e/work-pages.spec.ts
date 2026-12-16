import { expect, test, type Page } from "@playwright/test";

// The Findings section (owner amendment 6 of 2026-12-11): /findings/ is ONE page that holds the findings list with
// its filters, then "Open questions", "Leads" and "Graveyard" as sections with one "All N ... →" link each. The full
// lists, the facet pages and the record pages are drill-downs. Runs on the fixture build (scripts/e2e-build.sh).

const FULL_LISTS = ["/questions/", "/leads/", "/graveyard/"];
const RECORDS = ["/findings/FND-000001/", "/findings/FND-000090/", "/questions/QST-000001/", "/leads/LEAD-000001/", "/leads/LEAD-auto-FND-000001-1/",
  "/node/CON-merkle-tree/", "/node/TASK-000001/", "/node/REV-000001/", "/node/PIN-R0-bip/"];
// One route per page family, for the checks that run on every kind of page.
const FAMILIES = ["/findings/", "/findings/state/intake/", "/findings/FND-000001/", ...FULL_LISTS, "/questions/QST-000001/", "/leads/LEAD-000001/",
  "/leads/LEAD-auto-FND-000001-1/", "/node/TASK-000001/", "/node/SPC-state-management/"];

const count = async (page: Page, selector: string) => page.locator(selector).count();

test("/findings/ holds four sections in order: the findings list, open questions, leads and the graveyard", async ({ page }) => {
  await page.goto("/findings/");
  await expect(page.locator("main h1")).toHaveText("Findings");
  expect(await page.locator("main section[data-section]").evaluateAll((els) => els.map((e) => e.getAttribute("data-section")))).toEqual(["findings", "questions", "leads", "graveyard"]);
  await expect(page.locator("main h2:visible")).toHaveText(["Open questions", "Leads", "Graveyard"]);

  // The findings list: every finding in one table, with a count that matches its rows.
  const rows = await count(page, "section[data-section='findings'] #findings-table tbody tr");
  expect(rows).toBeGreaterThanOrEqual(8);
  await expect(page.locator("[data-findings-count]")).toContainText(`${rows} findings`);
  await expect(page.locator("#findings-table thead th")).toHaveText(["ID", "Title", "State", "Severity", "Reported"]);

  // Each of the other three: one sentence, at most ten rows, one link to the full list.
  for (const [key, href, noun] of [["questions", "/questions/", "questions?"], ["leads", "/leads/", "leads?"], ["graveyard", "/graveyard/", "entr(y|ies)"]] as const) {
    const sec = page.locator(`section[data-section='${key}']`);
    await expect(sec, key).toHaveAttribute("id", key);
    await expect(sec.locator(".section-head + .note"), key).toHaveCount(1);
    const n = await sec.locator(`[data-rows='${key}'] > li`).count();
    expect(n, key).toBeGreaterThan(0);
    expect(n, key).toBeLessThanOrEqual(10);
    const all = sec.locator("a[data-all]");
    await expect(all, key).toHaveCount(1);
    await expect(all, key).toHaveAttribute("href", href);
    await expect(all, key).toHaveText(new RegExp(`^All \\d+ ${noun} →$`));
  }
  // The page says where its lower sections are, in a sentence, and the anchors exist.
  for (const id of ["questions", "leads", "graveyard"]) await expect(page.locator(`main .page-head a[href='#${id}']`)).toHaveCount(1);
});

test("the 'All N' links carry the counts of the full list pages", async ({ page }) => {
  await page.goto("/findings/");
  const n = async (key: string) => Number((await page.locator(`a[data-all='${key}']`).innerText()).match(/\d+/)?.[0]);
  const [questions, leads, entries] = [await n("questions"), await n("leads"), await n("graveyard")];
  await page.goto("/questions/");
  await expect(page.locator("[data-question-count]")).toContainText(new RegExp(`^${questions} questions?:`));
  expect((await count(page, "[data-asked-question]")) + (await count(page, "[data-question]")) + (await count(page, "[data-follow-up]"))).toBe(questions);
  await page.goto("/leads/");
  expect(await count(page, "[data-lead]")).toBe(leads);
  await expect(page.locator("[data-lead-count]")).toContainText(new RegExp(`^${leads} leads?,`));
  await page.goto("/graveyard/");
  expect(await count(page, "[data-entry]")).toBe(entries);
  await expect(page.locator("[data-graveyard-count]")).toContainText(String(entries));
});

test("the filters are plain links to the facet pages, with counts; no tabs, chips or second navigation", async ({ page }) => {
  await page.goto("/findings/");
  const filters = page.locator("[data-filters]");
  const hrefs = await filters.locator("a").evaluateAll((as) => as.map((a) => a.getAttribute("href") ?? ""));
  expect(hrefs.length).toBeGreaterThan(8);
  for (const h of hrefs) expect(h).toMatch(/^\/findings\/(about|type|state|claimed|verified|target|finder|origin|liar)\/[^/]+\/$/);
  await expect(filters.locator("[aria-current]")).toHaveCount(0);
  await expect(page.locator("main nav, main [role='tablist'], main [role='tab'], main .chip, main .tabs")).toHaveCount(0);
  await expect(page.locator("main [aria-current='page']")).toHaveCount(0);
  // What a finding is about, state and claimed severity are on screen; the other four facets are folded under "More filters".
  await expect(filters.locator("[data-facet='about'] a").first()).toBeVisible();
  await expect(filters.locator("[data-facet='state'] a").first()).toBeVisible();
  await expect(filters.locator("[data-facet='claimed'] a").first()).toBeVisible();
  await expect(filters.locator("[data-more-filters] > summary")).toHaveText("More filters");
  await expect(filters.locator("[data-facet='finder'] a").first()).toBeHidden();

  // A count beside a link is the number of rows on that facet page, and that page marks its own link.
  const link = filters.locator("[data-facet='claimed'] a[href='/findings/claimed/low/']");
  const stated = Number((await link.locator(".filter-n").innerText()).trim());
  await link.click();
  await expect(page).toHaveURL(/\/findings\/claimed\/low\/$/);
  await expect(page.locator("#findings-table tbody tr")).toHaveCount(stated);
  await expect(page.locator("main h1")).toHaveText("Findings with claimed severity “low”");
  const marked = page.locator("[data-filters] a[aria-current]");
  await expect(marked).toHaveCount(1);
  await expect(marked).toHaveAttribute("aria-current", "true");
  await expect(marked).toHaveAttribute("href", "/findings/claimed/low/");
  await expect(marked.locator(".filter-v")).toHaveCSS("font-weight", "600");
  await expect(page.locator("[data-findings-count] a[data-show-all]")).toHaveAttribute("href", "/findings/");
  await expect(page.locator("[data-findings-count]")).toContainText(`${stated} of 8 findings`);
  // A facet under "More filters" opens the fold on its own page.
  await page.goto("/findings/finder/erin-fixture/");
  await expect(page.locator("[data-more-filters]")).toHaveAttribute("open", "");
  await expect(page.locator("[data-filters] a[aria-current='true']")).toHaveText(/^erin-fixture\s*\d+$/);
});

test("filters can be combined on the page with JavaScript, on a phone too", async ({ page, javaScriptEnabled }) => {
  test.skip(!javaScriptEnabled, "the combine form is an enhancement; without JavaScript the facet pages do the work");
  for (const width of [1440, 390]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto("/findings/");
    await page.locator("[data-more-filters] > summary").click();
    await page.locator("#findings-filter select[name='state']").selectOption("accepted");
    const visible = page.locator("#findings-table tbody tr:visible");
    await expect(visible).toHaveCount(2);
    for (const r of await visible.all()) await expect(r).toHaveAttribute("data-state", "accepted");
    await expect(page.locator("#findings-filter output")).toHaveText("2 of 8 shown");
  }
});

test("a finding with a reading note shows it first, labelled, and the list shows its plain title", async ({ page }) => {
  await page.goto("/findings/FND-000002/");
  const note = page.locator("[data-reading-note]");
  await expect(note.locator("h2")).toHaveText("In plain words");
  await expect(note.locator("[data-plain-title]")).toHaveText("The text and the code check a signature's length in two different ways");
  await expect(note.locator("h3")).toHaveText(["What the text says", "The issue", "Does it matter", "What would fix it"]);
  await expect(note.locator("[data-note-words] > summary")).toHaveText("Words the finder uses");
  await expect(note).toContainText("not part of the finder's record");
  // The note comes before the finder's own text, whose summary heading then says whose it is.
  const order = await page.locator("main h2[id]").evaluateAll((hs) => hs.map((h) => h.id));
  expect(order.indexOf("note-h")).toBeLessThan(order.indexOf("claim-h"));
  await expect(page.locator("#claim-h")).toHaveText("The finder's summary");
  await page.goto("/findings/");
  await expect(page.locator("#findings-table tr:has(a[href='/findings/FND-000002/']) [data-row-plain]")).toHaveText("In plain words: The text and the code check a signature's length in two different ways");
  // A finding without a note keeps the plain layout.
  await page.goto("/findings/FND-000004/");
  await expect(page.locator("[data-reading-note]")).toHaveCount(0);
  await expect(page.locator("#claim-h")).toHaveText("In short");
});

test("the About filter lists the findings on one subject, and every merged row says what it is about", async ({ page }) => {
  await page.goto("/findings/");
  const first = page.locator("[data-filters] [data-facet]").first();
  await expect(first).toHaveAttribute("data-facet", "about");
  await expect(first.locator("a").first()).toContainText("SHRINCS specification");
  await first.locator("a").first().click();
  await expect(page).toHaveURL(/\/findings\/about\/spec\/$/);
  await expect(page.locator("h1")).toHaveText("Findings about: SHRINCS specification");
  const rows = page.locator("#findings-table tbody tr");
  expect(await rows.count()).toBeGreaterThan(0);
  for (const r of await rows.all()) {
    expect((await r.getAttribute("data-about"))!.split(" ")).toContain("spec");
    await expect(r.locator("[data-row-about]")).toContainText("About: ");
  }
});

test("a finding page has one h1 and its header fields, then the body, then evidence and history", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/findings/FND-000001/");
  await expect(page.locator("h1")).toHaveCount(1);
  await expect(page.locator("h1")).toHaveText("Restored signer state can reuse a stateful leaf");
  await expect(page.locator("[data-finding-id]")).toHaveText("FND-000001");
  await expect(page.locator("[data-finding-kicker]")).toHaveText("Confirmed finding");
  const fields = page.locator("dl[data-finding-labels]");
  await expect(fields.locator("dt")).toHaveText(["State", "Severity", "Type", "About", "Target", "Found by", "Reported"]);
  // What the finding is about: a header field that links to the filtered list, one sentence, and the folded key to the terms.
  await expect(fields.locator("[data-field='about'] dd a")).toHaveAttribute("href", "/findings/about/spec/");
  await expect(fields.locator("[data-field='about'] dd a")).toHaveText("SHRINCS specification");
  await expect(page.locator("[data-scope-note]")).toHaveAttribute("data-core", "yes");
  await expect(page.locator("[data-scope-note]")).toContainText("This finding is about the SHRINCS specification text");
  await expect(page.locator("details[data-terms] > summary")).toHaveText("Terms this page uses");
  await expect(page.locator("details[data-terms] dl")).toBeHidden();
  // The summary leads and the exact claim follows it.
  await expect(page.locator("#claim-h")).toHaveText("In short");
  expect(await page.evaluate(() => !!(document.querySelector("[data-finding-summary]")!.compareDocumentPosition(document.querySelector("[data-finding-claim]")!) & Node.DOCUMENT_POSITION_FOLLOWING))).toBe(true);
  await expect(fields.locator("[data-field='state'] dd")).toHaveText(/accepted/);
  await expect(fields.locator("[data-field='severity'] dd")).toContainText("claimed: medium");
  await expect(fields.locator("[data-field='severity'] dd")).toContainText("verified: medium");
  await expect(fields.locator("[data-field='type'] dd a")).toHaveAttribute("href", "/findings/type/sec/");
  await expect(fields.locator("[data-field='targets'] dd a")).toHaveAttribute("href", "/node/SPC-state-management/");
  await expect(fields.locator("[data-field='finder'] dd a[data-person]")).toHaveCount(2);
  await expect(fields.locator("[data-field='date'] dd time")).toHaveAttribute("datetime", "2026-12-01");
  // The header is above the fold and the claim starts right under it.
  expect((await fields.boundingBox())!.y + (await fields.boundingBox())!.height).toBeLessThan(420);
  // Order: claim and write-up, then evidence, then review outcome, then history.
  const order = await page.locator("main h2[id]").evaluateAll((hs) => hs.map((h) => h.id));
  const at = (id: string) => { const i = order.indexOf(id); expect(i, id).toBeGreaterThanOrEqual(0); return i; };
  expect(at("claim-h")).toBeLessThan(at("detail-h"));
  expect(at("detail-h")).toBeLessThan(at("writeup-h"));
  expect(at("writeup-h")).toBeLessThan(at("pins-h"));
  expect(at("pins-h")).toBeLessThan(at("ev-h"));
  expect(at("ev-h")).toBeLessThan(at("quorum-h"));
  expect(at("quorum-h")).toBeLessThan(at("reviews-h"));
  expect(at("reviews-h")).toBeLessThan(at("gy-h"));
  expect(at("gy-h")).toBeLessThan(at("disc-h"));
  // No breadcrumb and no kicker line of the old theme; the layout's back link is the only way up.
  await expect(page.locator("main .crumb, main .kicker")).toHaveCount(0);
  await expect(page.locator("main [data-back-link]")).toHaveCount(1);
});

test("an unreviewed claim says so in its header and shows when it was received", async ({ page }) => {
  await page.goto("/findings/FND-000090/");
  await expect(page.locator("h1")).toHaveText("Intake fixture: unscreened critical claim");
  await expect(page.locator("[data-finding-kicker]")).toHaveText("Unreviewed claim");
  const fields = page.locator("dl[data-finding-labels]");
  await expect(fields.locator("[data-field='severity'] dd")).toContainText("claimed: critical");
  await expect(fields.locator("[data-field='severity'] dd")).toContainText("verified: not yet");
  await expect(fields.locator("[data-field='date'] dt")).toHaveText("Received");
  await expect(fields.locator("[data-field='date'] dd time")).toHaveText(/^\d{4}-\d{2}-\d{2} \d{2}:\d{2} UTC$/);
  await expect(page.locator("[data-intake] time").first()).toHaveText(/^\d{4}-\d{2}-\d{2} \d{2}:\d{2} UTC$/);
});

test("prose on a finding page keeps to the reading column at 1440px", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/findings/FND-000001/");
  const widths = await page.locator("main .record .prose-ugc > p, main .record > section > p").evaluateAll((ps) => ps.map((p) => {
    const probe = document.createElement("span");
    probe.textContent = "0".repeat(72);
    probe.style.cssText = "position:absolute;visibility:hidden;white-space:nowrap";
    p.appendChild(probe);
    const ch72 = probe.getBoundingClientRect().width;
    probe.remove();
    return { width: p.getBoundingClientRect().width, ch72 };
  }));
  expect(widths.length).toBeGreaterThan(5);
  for (const w of widths) expect(w.width).toBeLessThanOrEqual(w.ch72 + 1);
});

for (const route of RECORDS) {
  test(`record page ${route}: one h1, the identifier above it, header fields under it`, async ({ page }) => {
    const res = await page.goto(route);
    expect(res?.status()).toBe(200);
    await expect(page.locator("h1")).toHaveCount(1);
    const id = decodeURIComponent(route.split("/").filter(Boolean).pop()!);
    const record = page.locator(`main .record[data-record='${id}']`);
    await expect(record).toHaveCount(1);
    await expect(record.locator(".record-kicker .mono")).toHaveText(id);
    const fields = record.locator("dl.record-fields");
    await expect(fields).toHaveCount(1);
    expect(await fields.locator("dt").count()).toBeGreaterThanOrEqual(3);
    // Kicker, h1 and fields come in that order, before the first section heading.
    expect(await page.evaluate(() => {
      const q = (s: string) => document.querySelector(s)!;
      const before = (a: Element, b: Element) => !!(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
      return before(q(".record-kicker"), q("h1")) && before(q("h1"), q("dl.record-fields")) && before(q("dl.record-fields"), q("main h2"));
    })).toBe(true);
    await expect(page.locator("main .crumb, main .kicker")).toHaveCount(0);
    await expect(page.locator("main [data-back-link]")).toHaveCount(1);
  });
}

test("question, lead and node pages state type, state and credit in the header fields", async ({ page }) => {
  await page.goto("/questions/QST-000001/");
  const q = page.locator("dl[data-record-fields]");
  await expect(q.locator("dt")).toContainText(["Status", "Answer", "Asked by", "Type", "Written by", "Created"]);
  await expect(q.locator("dd a[href='/questions/']")).toHaveText("question");
  await page.goto("/leads/LEAD-000001/");
  const l = page.locator("dl[data-record-fields]");
  await expect(l.locator("[data-state='investigating']")).toHaveCount(1);
  await expect(l.locator("dd a[href='/leads/']")).toHaveText("lead");
  await expect(l.locator("[data-credit] a[data-person]")).toHaveCount(1);
  await expect(page.locator("[data-lead-outcome] dt")).toHaveText(["Suggested task kind", "Resulting tasks", "Resulting findings"]);
  await page.goto("/node/TASK-000001/");
  const t = page.locator("dl[data-record-fields]");
  await expect(t.locator("dt")).toContainText(["Task state", "Slots", "Type"]);
  await expect(t.locator("dd").nth(1)).toHaveText(/^\d+ of \d+ leased, \d+ fulfilled$/);
  // A graph-node view of a record with its own page points to that page; the page itself does not point to itself.
  await page.goto("/node/LEAD-000001/");
  await expect(page.locator("dl[data-record-fields] dd a[href='/leads/LEAD-000001/']")).toHaveCount(1);
  await page.goto("/leads/LEAD-000001/");
  await expect(page.locator("dl[data-record-fields] dd a[href='/leads/LEAD-000001/']")).toHaveCount(0);
});

test("pinned references retain symbols and line ranges together or separately", async ({ page }) => {
  for (const [id, location] of [
    ["COD-bip-impl-sign", "fixture_sign_symbol · 20-32"],
    ["IMP-bip-impl", "fixture_sign_symbol"],
    ["SPC-state-management", "2874-2900"],
  ] as const) {
    await page.goto(`/node/${id}/`);
    const row = page.locator("table[data-pins] tbody tr");
    await expect(row).toHaveCount(1);
    await expect(row.locator("td").nth(2)).toHaveText(location);
  }

  await page.goto("/node/TASK-000002/");
  const pinOnly = page.locator("table[data-pins] tbody tr").filter({ hasText: "PIN-R0-bip-impl" });
  await expect(pinOnly.locator("td").nth(1)).toHaveText("none");
  await expect(pinOnly.locator("td").nth(2)).toHaveText("none");
});

test("the facts of a record are labelled rows: dates as time elements, empty lists in words", async ({ page }) => {
  await page.goto("/node/TASK-000001/");
  const facts = page.locator("dl[data-facts]");
  await expect(facts.locator("dt").first()).toHaveText(/^[A-Z][a-z]/); // sentence-case labels, not raw keys
  await expect(facts.locator("dt", { hasText: /_/ })).toHaveCount(0);
  await expect(facts.locator("dt", { hasText: "License" })).toHaveCount(1);
  await page.goto("/leads/LEAD-000001/");
  await expect(page.locator("main")).not.toContainText("[]");
  await expect(page.locator("[data-lead-outcome]")).toContainText("none yet");
});

for (const route of FAMILIES) {
  test(`no sideways overflow at 390px: ${route}`, async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(route);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
    // Nothing that is not inside its own scroll box may stick out to the right.
    const out = await page.evaluate(() => {
      const scrolls = (el: Element | null): boolean => !!el && el !== document.body && (/(auto|scroll)/.test(getComputedStyle(el).overflowX) || scrolls(el.parentElement));
      return [...document.querySelectorAll("main *")].filter((e) => {
        const r = e.getBoundingClientRect();
        return r.width > 0 && r.height > 1 && r.right > 391 && !scrolls(e) && getComputedStyle(e).position !== "absolute";
      }).slice(0, 4).map((e) => `${e.tagName.toLowerCase()}.${String(e.className).split(" ")[0]} right=${Math.round(e.getBoundingClientRect().right)}`);
    });
    expect(out).toEqual([]);
  });
}

test("on a phone the findings list is stacked rows: state, severity and date stay on screen", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/findings/");
  const boxes = await page.locator("#findings-table tbody tr").evaluateAll((rows) => rows.map((tr) => {
    const r = (sel: string) => tr.querySelector(sel)!.getBoundingClientRect();
    return { id: r("td a.mono"), state: r("[data-state]"), sev: r("[data-severity]"), date: r("time"), row: tr.getBoundingClientRect() };
  }));
  expect(boxes.length).toBeGreaterThanOrEqual(8);
  for (const b of boxes) {
    for (const part of [b.id, b.state, b.sev, b.date]) {
      expect(part.left).toBeGreaterThanOrEqual(0);
      expect(part.right).toBeLessThanOrEqual(390);
    }
    expect(b.state.left).toBeGreaterThan(b.id.right); // first line: identifier, then the state at the right
    expect(b.state.top).toBeLessThan(b.id.bottom);
    expect(b.sev.top).toBeGreaterThan(b.id.bottom - 1); // last line: severity, with the date at the right
    expect(b.date.top).toBeGreaterThan(b.id.bottom - 1);
    // The state and the date share the right-hand column and both end on the row's right edge, whatever their widths.
    expect(Math.abs(b.state.right - b.row.right)).toBeLessThanOrEqual(0.5);
    expect(Math.abs(b.date.right - b.row.right)).toBeLessThanOrEqual(0.5);
  }
  // It is still a table for assistive technology.
  await expect(page.getByRole("table", { name: "Findings" })).toHaveCount(1);
  expect(await page.getByRole("table", { name: "Findings" }).getByRole("row").count()).toBe(boxes.length + 1);
});

test("on a phone a link outside prose is a 44px target: table cells, row lists, header fields, definition rows, link lists", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  // Links that stand alone in a cell, a field or a row. Links inside running prose are not covered here.
  const ALONE = [".table-scroll td a", ".rowlist a", ".record-fields dd a", ".kv dd a", ".link-list a", ".entry a", ".review > h3 a", ".review > p a", "[data-implementer-entry] > p a",
    ".more-link a", ".list-count a", ".filter-row a"].join(", ");
  let seen = 0;
  for (const route of [...FAMILIES, "/findings/FND-000002/", "/node/REV-000001/", "/node/PIN-R0-bip/"]) {
    await page.goto(route);
    // An inline link that wraps has one box per line; the smallest box is the one that counts.
    const links = await page.locator("main").evaluate((m, sel) => [...m.querySelectorAll<HTMLElement>(sel)]
      .filter((a) => a.getClientRects().length > 0)
      .map((a) => ({ text: a.innerText.trim().slice(0, 32), height: Math.min(...[...a.getClientRects()].map((r) => r.height)) })), ALONE);
    seen += links.length;
    expect(links.filter((l) => l.height < 44), route).toEqual([]);
  }
  expect(seen).toBeGreaterThan(200);
});

test("the taller targets move no text: a record page is laid out the same with and without them", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  // The links that stay inline and get vertical padding only (pages-b.css).
  const INLINE = ".record-fields dd a, .kv dd a, .row-meta a, .entry-subject a, .entry-credit a, .review > h3 a, .review > p a";
  for (const route of ["/findings/FND-000001/", "/node/SPC-state-management/", "/graveyard/"]) {
    await page.goto(route);
    const layout = () => page.locator("main").evaluate((m, sel) => [...m.querySelectorAll<HTMLElement>(sel)].map((a) => {
      const range = document.createRange();
      range.selectNodeContents(a);
      return Math.round(range.getBoundingClientRect().top + window.scrollY);
    }).concat(document.documentElement.scrollHeight), INLINE);
    const heights = () => page.locator("main").evaluate((m, sel) => [...m.querySelectorAll<HTMLElement>(sel)].map((a) => a.getClientRects()[0]!.height), INLINE);
    const padded = await layout();
    expect(padded.length, route).toBeGreaterThan(3);
    expect(Math.min(...await heights()), route).toBeGreaterThanOrEqual(44);
    // The same links with the padding taken away: they shrink back to the text, and every line and the page height stay put.
    await page.locator("main").evaluate((m, sel) => { for (const a of m.querySelectorAll<HTMLElement>(sel)) a.style.setProperty("padding-block", "0", "important"); }, INLINE);
    expect(Math.max(...await heights()), route).toBeLessThanOrEqual(30);
    expect(await layout(), route).toEqual(padded);
  }
});

test("an anchor on a record page lands just under the pinned header, not twice the offset below it", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  for (const [route, id] of [["/findings/FND-000001/", "detail-h"], ["/findings/FND-000001/", "REV-000001"], ["/graveyard/", "GRV-auto-FND-000006"]] as const) {
    await page.goto(`${route}#${id}`);
    const gap = () => page.evaluate((target) => document.getElementById(target)!.getBoundingClientRect().top - document.querySelector(".site-header")!.getBoundingClientRect().bottom, id);
    // The root scroll padding is the header height plus 20px: the target sits 20px under the header's rule.
    await expect.poll(gap, { message: `${route}#${id}` }).toBeGreaterThanOrEqual(15);
    expect(await gap(), `${route}#${id}`).toBeLessThanOrEqual(25);
  }
});

test("every data table sits in its own keyboard-focusable scroll box", async ({ page }) => {
  for (const route of ["/findings/", "/findings/FND-000001/", ...FULL_LISTS, "/node/TASK-000001/", "/node/FND-000001/"]) {
    await page.goto(route);
    const bare = await page.locator("main table").evaluateAll((ts) => ts
      .filter((t) => !t.closest(".prose-ugc") && !t.parentElement!.matches(".table-scroll[tabindex='0'][role='region'][aria-label]"))
      .map((t) => t.outerHTML.slice(0, 80)));
    expect(bare, route).toEqual([]);
    // No two scroll regions on a page share a name.
    const names = await page.locator("main .table-scroll").evaluateAll((els) => els.map((e) => e.getAttribute("aria-label")));
    expect(new Set(names).size, route).toBe(names.length);
  }
});

test("timestamps are time elements in the site's one format; no raw ISO text", async ({ page }) => {
  for (const route of FAMILIES) {
    await page.goto(route);
    // The snapshot note and the Implementer section are shared components of the About section; they are checked there.
    const times = await page.locator("main time").evaluateAll((els) => els
      .filter((t) => !t.closest("[data-snapshot-time], [data-implementer-section]"))
      .map((t) => ({ datetime: t.getAttribute("datetime") ?? "", text: (t.textContent ?? "").trim() })));
    for (const t of times) {
      expect(t.datetime, route).toMatch(/^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}:\d{2}Z)?$/);
      expect(t.text, route).toMatch(/^\d{4}-\d{2}-\d{2}( \d{2}:\d{2} UTC)?$/);
    }
    const text = await page.locator("main").evaluate((m) => {
      const copy = m.cloneNode(true) as HTMLElement;
      copy.querySelectorAll("[data-snapshot-time], [data-implementer-section], .prose-ugc, [data-untrusted]").forEach((e) => e.remove());
      return copy.textContent ?? "";
    });
    expect(text, route).not.toMatch(/\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/);
  }
  // Every row of a list carries its date as a time element.
  await page.goto("/findings/");
  expect(await count(page, "#findings-table tbody td:last-child time")).toBe(await count(page, "#findings-table tbody tr"));
  expect(await count(page, "[data-rows] .row-date time")).toBe(await count(page, "[data-rows] > li"));
  await page.goto("/graveyard/");
  expect(await count(page, "[data-entry] .entry-meta time")).toBe(await count(page, "[data-entry]"));
});

test("profiles link both open and closed API questions and captured questions", async ({ page }) => {
  for (const [login, question] of [["bob-fixture", "ASK-000001"], ["carol-fixture", "ASK-000002"]] as const) {
    await page.goto(`/people/${login}/`);
    const link = page.locator("[data-asked-swarm] a[href^='/questions/#']");
    await expect(link).toHaveText(question);
    await expect(link).toHaveAttribute("href", `/questions/#${question}`);
    await link.click();
    await expect(page.locator(`[data-asked-question="${question}"] a[href="/people/${login}/"]`)).toHaveCount(1);
  }

  await page.goto("/people/frank-fixture/");
  const captured = page.locator("[data-questions-asked] a");
  await expect(captured).toHaveText(["QST-000001", "QST-000002"]);
  await expect(captured.first()).toHaveAttribute("href", "/questions/QST-000001/");
  await captured.first().click();
  await expect(page.locator("main a[href='/people/frank-fixture/']").first()).toBeVisible();
});

test("counts use the right plural", async ({ page }) => {
  await page.goto("/findings/");
  await expect(page.locator("a[data-all='leads']")).toHaveText("All 1 lead →");
  await expect(page.locator("section[data-section='leads'] .section-head > p")).toHaveText("1 lead");
  await expect(page.locator("section[data-section='graveyard'] .section-head > p")).toHaveText("4 entries");
  await page.goto("/leads/");
  await expect(page.locator("[data-lead-count]")).toContainText(/^1 lead,/);
  await page.goto("/questions/");
  await expect(page.locator("main .section-head > p").first()).toHaveText("1 question");
  for (const route of FAMILIES) {
    await page.goto(route);
    expect(await page.locator("main").innerText(), route).not.toMatch(/\b1 (findings|questions|leads|entries|follow-ups|proposals|slots|targets)\b/);
  }
});

test("a long generated identifier breaks once at most and loses no character", async ({ page }) => {
  await page.goto("/questions/");
  const id = page.locator("[data-follow-up='LEAD-auto-FND-000001-1'] td:first-child a");
  await expect(id).toHaveText("LEAD-auto-FND-000001-1");
  expect(await id.evaluate((a) => ({ wbr: a.querySelectorAll("wbr").length, parts: [...a.querySelectorAll("span")].map((s) => getComputedStyle(s).whiteSpace) }))).toEqual({ wbr: 1, parts: ["nowrap", "nowrap"] });
  // On a wide screen it stays on one line.
  await page.setViewportSize({ width: 1440, height: 900 });
  const lines = await id.evaluate((a) => { const cs = getComputedStyle(a); return (a.getBoundingClientRect().height - parseFloat(cs.paddingTop) - parseFloat(cs.paddingBottom)) / parseFloat(cs.lineHeight); });
  expect(Math.round(lines)).toBe(1);
});

test("the graveyard keeps one anchor per entry, and a finding links to its entry", async ({ page }) => {
  await page.goto("/findings/FND-000003/");
  const link = page.locator("section[aria-labelledby='gy-h'] a[href='/graveyard/#GRV-auto-FND-000003']");
  await expect(link).toHaveCount(1);
  await link.click();
  await expect(page).toHaveURL(/\/graveyard\/#GRV-auto-FND-000003$/);
  await expect(page.locator("li[id='GRV-auto-FND-000003']")).toBeInViewport();
  await expect(page.locator("li[id='GRV-auto-FND-000003']")).toContainText("withdrawn");
});

test("old-theme leftovers are gone: no uppercase transforms, nothing under 13px, labels in sentence case", async ({ page }) => {
  for (const route of FAMILIES) {
    await page.goto(route);
    const found = await page.locator("main").evaluate((m) => {
      const els = [...m.querySelectorAll("*")].filter((el) => {
        const r = el.getBoundingClientRect();
        return r.width > 1 && r.height > 1 && [...el.childNodes].some((n) => n.nodeType === 3 && (n.textContent ?? "").trim() !== "");
      });
      return {
        upper: els.filter((el) => getComputedStyle(el).textTransform === "uppercase").map((el) => (el.textContent ?? "").trim().slice(0, 30)),
        tiny: els.filter((el) => parseFloat(getComputedStyle(el).fontSize) < 13).map((el) => `${getComputedStyle(el).fontSize} ${(el.textContent ?? "").trim().slice(0, 30)}`),
        shaped: els.filter((el) => { const s = getComputedStyle(el); return s.boxShadow !== "none" || s.clipPath !== "none" || s.backgroundImage !== "none"; }).map((el) => el.tagName),
      };
    });
    expect(found, route).toEqual({ upper: [], tiny: [], shaped: [] });
    // Headings in sentence case: no heading in capitals (identifiers aside).
    for (const h of await page.locator("main :is(h1, h2, h3)").allInnerTexts()) expect(h === h.toUpperCase() && /[A-Z]{4,} [A-Z]{4,}/.test(h), `${route}: ${h}`).toBe(false);
  }
});

test("the site's own text on these pages does not use the banned word", async ({ page }) => {
  const banned = new RegExp(["quan", "tum"].join("") + "|\\b" + ["P", "QC"].join("") + "\\b", "i");
  for (const route of FAMILIES) {
    await page.goto(route);
    const own = await page.evaluate(() => {
      const copy = document.documentElement.cloneNode(true) as HTMLElement;
      // Titles and bodies of records are data, not site copy.
      copy.querySelectorAll(".prose-ugc, [data-untrusted], .verbatim, .row-title, .col-title, title, meta[property='og:title'], meta[name='twitter:title']").forEach((e) => e.remove());
      return copy.outerHTML;
    });
    expect(banned.test(own), route).toBe(false);
  }
});
