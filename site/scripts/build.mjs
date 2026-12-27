// Build the site.
//
// The site is a folder of markdown and a script that turns it into HTML. It
// is small on purpose: a spec, a skill and an example do not need a
// framework, and a framework would be a second thing to keep up to date.
//
// Sources:
//   content/pages/<lang>/**.md  pages written for this site
//   ../../spec/v1.md              the specification
//   ../../skills/cmdspec/**      the skill
//   ../../examples/**             the example documents
//
// Output: public/ — served by a Worker as static assets.

import { readFile, writeFile, mkdir, readdir, rm, cp } from "node:fs/promises";
import { existsSync } from "node:fs";
import { dirname, join, relative, extname } from "node:path";
import { fileURLToPath } from "node:url";
import matter from "gray-matter";
import MarkdownIt from "markdown-it";

const here = dirname(fileURLToPath(import.meta.url));
const site = join(here, "..");
const repo = join(site, "..");
const out = join(site, "public");

const config = JSON.parse(await readFile(join(site, "src/site.json"), "utf8"));
const layout = await readFile(join(site, "src/layout.html"), "utf8");

// The content is ours: the pages use a little HTML for the card grid.
const md = new MarkdownIt({ html: true, linkify: true, typographer: false });

const LANGS = {
  en: { label: "English", other: "zh" },
  zh: { label: "中文", other: "en" },
};

/** The pages of the site, keyed by their path without a language prefix. */
const pages = [];

async function readAll(dir) {
  const out = [];
  if (!existsSync(dir)) return out;
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...(await readAll(path)));
    else out.push(path);
  }
  return out;
}

function frontMatterOf(text) {
  const parsed = matter(text);
  return { data: parsed.data, content: parsed.content };
}

async function addPage({ lang, path, title, desc, content, source }) {
  pages.push({ lang, path, title, desc, content, source });
}

async function loadContentPages() {
  for (const lang of Object.keys(LANGS)) {
    const dir = join(site, "content", "pages", lang);
    for (const file of await readAll(dir)) {
      if (extname(file) !== ".md") continue;
      const { data, content } = frontMatterOf(await readFile(file, "utf8"));
      const path = relative(dir, file).replace(/\.md$/, "").replace(/\\/g, "/");
      await addPage({
        lang,
        path: path === "index" ? "" : path,
        title: data.title,
        desc: data.desc ?? config.description,
        content: md.render(content),
        source: file,
      });
    }
  }
}

async function loadSpec() {
  const file = join(repo, "spec", "v1.md");
  const { data, content } = frontMatterOf(await readFile(file, "utf8"));
  await addPage({
    lang: "en",
    path: "schema/v1",
    title: data.title ?? "cmdspec v1",
    desc: data.desc ?? "The cmdspec specification: how a command tree is declared in YAML.",
    content: md.render(content),
    source: file,
  });
}

async function loadSkill() {
  const dir = join(repo, "skills", "cmdspec");
  const files = await readAll(dir);
  const readmes = files.filter((f) => extname(f) === ".md");
  for (const file of readmes) {
    const { data, content } = frontMatterOf(await readFile(file, "utf8"));
    const rel = relative(dir, file).replace(/\\/g, "/");
    const path = rel === "SKILL.md" ? "skills/cmdspec" : `skills/cmdspec/${rel.replace(/\.md$/, "")}`;
    const heading = content.match(/^#\s+(.*)$/m);
    const paragraph = content
      .split("\n")
      .map((l) => l.trim())
      .find((l) => l && !l.startsWith("#") && !l.startsWith("---"));
    await addPage({
      lang: "en",
      path,
      title: data.title ?? heading?.[1] ?? rel,
      desc: data.description ?? paragraph ?? "The cmdspec skill.",
      content: md.render(content),
      source: file,
    });
  }
  return files;
}

async function loadSkillsIndex() {
  const dir = join(repo, "skills");
  const entries = await readdir(dir, { withFileTypes: true });
  const items = [];
  for (const entry of entries) {
    if (!entry.isDirectory()) continue;
    const file = join(dir, entry.name, "SKILL.md");
    if (!existsSync(file)) continue;
    const { data } = frontMatterOf(await readFile(file, "utf8"));
    items.push({ name: entry.name, desc: data.description ?? "" });
  }
  if (items.length === 0) return;
  const body = [
    "The skills of this repository, as an agent reads them. Each one is a",
    "directory with a `SKILL.md` and the references it links to; the raw files",
    "are mirrored here, one for one.",
    "",
    ...items.map((i) => `- [${i.name}](/skills/${i.name}/) — ${i.desc}`),
  ].join("\n");
  await addPage({
    lang: "en",
    path: "skills",
    title: "Skills",
    desc: "The skills of this repository, mirrored raw and rendered.",
    content: md.render(body),
    source: dir,
  });
}

function navHtml(lang, currentPath) {
  return config.nav
    .map((item) => {
      // A page that exists in this language links to its translation; a page
      // that exists only in English keeps its own address.
      const here = pages.find((p) => p.lang === lang && p.path === item.href.replace(/^\//, "").replace(/\/$/, ""));
      const href = here ? pageUrl(lang, here.path) : item.href;
      const cls = item.href === currentPath || item.href.replace(/^\//, "").replace(/\/$/, "") === currentPath ? ' class="current"' : "";
      return `<a href="${href}"${cls}>${item.title}</a>`;
    })
    .join("\n      ");
}

function pageUrl(lang, path) {
  const prefix = lang === "en" ? "" : `/${lang}`;
  const tail = path ? `/${path}` : "";
  return `${prefix}${tail}/`.replace(/\/+$/, "/");
}

function alternates(lang, path) {
  const tags = [];
  const self = pageUrl(lang, path);
  tags.push(`<link rel="alternate" hreflang="${lang}" href="${config.origin}${self}">`);
  const other = LANGS[lang].other;
  const otherPath = pages.find((p) => p.lang === other && p.path === path);
  if (otherPath) {
    tags.push(
      `<link rel="alternate" hreflang="${other}" href="${config.origin}${pageUrl(other, path)}">`,
    );
  } else {
    tags.push(
      `<link rel="alternate" hreflang="${other}" href="${config.origin}${pageUrl(other, "")}">`,
    );
  }
  tags.push(`<link rel="alternate" hreflang="x-default" href="${config.origin}${self}">`);
  return tags.join("\n");
}

function langSwitchHtml(lang, path) {
  const parts = [];
  for (const [code, meta] of Object.entries(LANGS)) {
    const target = pages.find((p) => p.lang === code && p.path === path);
    const href = target ? pageUrl(code, path) : pageUrl(code, "");
    const cls = code === lang ? ' class="current"' : "";
    parts.push(`<a href="${href}"${cls}${code === lang ? ' aria-current="true"' : ""}>${meta.label}</a>`);
  }
  return `<div class="langswitch">${parts.join("")}</div>`;
}

function render(page) {
  const root = page.lang === "en" ? "" : `/${page.lang}`;
  let html = layout
    .replaceAll("{{title}}", page.title)
    .replaceAll("{{description}}", page.desc ?? "")
    .replaceAll("{{lang}}", page.lang)
    .replaceAll("{{canonical}}", `${config.origin}${pageUrl(page.lang, page.path)}`)
    .replaceAll("{{alternates}}", alternates(page.lang, page.path))
    .replaceAll("{{root}}", root + "/")
    .replaceAll("{{repo}}", config.repo)
    .replaceAll("{{brand.name}}", config.brand.name)
    .replaceAll("{{brand.sub}}", config.brand.sub)
    .replaceAll("{{nav}}", navHtml(page.lang, page.path))
    .replaceAll("{{langswitch}}", langSwitchHtml(page.lang, page.path))
    .replaceAll("{{content}}", page.content);
  // A page without a heading of its own gets the title as one. The title is
  // the answer the reader came for; it should be on the page, not only in the
  // tab.
  if (!/<h1[\s>]/.test(page.content)) {
    html = html.replace('<article class="prose">', `<article class="prose">\n<h1>${page.title}</h1>`);
  }
  return html;
}

async function writePage(page) {
  const dir = join(out, page.lang === "en" ? page.path : join(page.lang, page.path));
  await mkdir(dir, { recursive: true });
  await writeFile(join(dir, "index.html"), render(page));
}

async function writeRawMirrors(skillFiles) {
  // The skill is mirrored raw, so an agent can fetch the file as it is.
  for (const file of skillFiles) {
    const rel = relative(repo, file).replace(/\\/g, "/");
    const dest = join(out, rel);
    await mkdir(dirname(dest), { recursive: true });
    await cp(file, dest);
  }
  for (const file of await readAll(join(repo, "examples"))) {
    const rel = relative(repo, file).replace(/\\/g, "/");
    const dest = join(out, rel);
    await mkdir(dirname(dest), { recursive: true });
    await cp(file, dest);
  }
  await cp(join(repo, "spec", "v1.md"), join(out, "schema", "v1.md"));
}

async function writeLlmsTxt() {
  const lines = [
    `# ${config.brand.name}`,
    "",
    `> ${config.description}`,
    "",
    "## Pages",
    "",
  ];
  for (const page of pages) {
    if (page.lang !== "en") continue;
    lines.push(`- [${page.title}](${config.origin}${pageUrl("en", page.path)}): ${page.desc ?? ""}`);
  }
  lines.push(
    "",
    "## The skill",
    "",
    `- [cmdspec](${config.origin}/skills/cmdspec/): how to write a cmdspec document, and what the rules mean. The raw file is at ${config.origin}/skills/cmdspec/SKILL.md.`,
    "",
  );
  await writeFile(join(out, "llms.txt"), lines.join("\n"));
}

async function writeSitemap() {
  const urls = pages.map(
    (page) =>
      `  <url><loc>${config.origin}${pageUrl(page.lang, page.path)}</loc></url>`,
  );
  await writeFile(
    join(out, "sitemap.xml"),
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.join("\n")}\n</urlset>\n`,
  );
  await writeFile(
    join(out, "robots.txt"),
    `User-agent: *\nAllow: /\n\nSitemap: ${config.origin}/sitemap.xml\n`,
  );
}

async function main() {
  await rm(out, { recursive: true, force: true });
  await mkdir(out, { recursive: true });

  await loadContentPages();
  await loadSkillsIndex();
  await loadSpec();
  const skillFiles = await loadSkill();

  for (const page of pages) await writePage(page);
  await writeRawMirrors(skillFiles);
  await writeLlmsTxt();
  await writeSitemap();

  await cp(join(site, "src", "style.css"), join(out, "style.css"));
  await cp(join(site, "src", "site.js"), join(out, "site.js"));

  console.log(`built ${pages.length} pages into ${relative(repo, out)}`);
}

await main();
