// A site's README on its overview. `marked` only splits the Markdown into
// tokens; every element here is ours, so nothing in the file can run or load
// anything: HTML is read for its text, links and structure, and images show
// as their description (the app never fetches a project's remote images).

import { useQuery } from "@tanstack/react-query";
import { BookOpen, Copy, Image as ImageIcon } from "lucide-react";
import { marked, type MarkedToken, type Token, type Tokens } from "marked";
import { createContext, Fragment, type ReactNode, useContext, useMemo, useRef, useState } from "react";

import { Section } from "@/components/page";
import { Button } from "@/components/ui/button";
import { useDefaultEditorName, useOpenInEditor } from "@/hooks/use-editors";
import { request } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import type { ProjectView } from "@/lib/protocol";
import { copyText, openInBrowser } from "@/lib/system";
import { cn } from "@/lib/utils";

/** How much shows before "Show all". */
const PREVIEW_BLOCKS = 14;
const PREVIEW_CHARS = 2200;

/** What a link in the text does (outside links, files, headings). */
const Follow = createContext<(href: string) => (() => void) | null>(() => null);

export function SiteReadme({ site }: { site: ProjectView }) {
  const readme = useQuery({
    queryKey: ["readme", site.name],
    queryFn: async () => (await request({ type: "site_readme", site: site.name }, "readme")).readme,
    refetchInterval: 15_000,
    retry: false,
  }).data;
  const editor = useDefaultEditorName();
  const openEditor = useOpenInEditor();
  const [all, setAll] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const blocks = useMemo(() => (readme?.markdown ? marked.lexer(readme.text).filter(shows) : []), [readme]);
  const preview = useMemo(() => {
    let chars = 0;
    const end = blocks.findIndex((b, i) => i >= PREVIEW_BLOCKS || (chars += b.raw.length) > PREVIEW_CHARS);
    // A few lines left aren't worth a button.
    const left = end < 0 ? 0 : blocks.slice(end).reduce((sum, b) => sum + b.raw.length, 0);
    return left < 400 ? blocks.length : Math.max(1, end);
  }, [blocks]);

  if (!readme) return null;
  const cut = !all && preview < blocks.length;

  const follow = (href: string) => {
    if (/^https?:\/\//i.test(href)) return () => void openInBrowser(href);
    if (href.startsWith("#")) {
      const id = decode(href.slice(1)).toLowerCase();
      return () => {
        setAll(true);
        requestAnimationFrame(() =>
          box.current?.querySelector(`[data-anchor="${CSS.escape(id)}"]`)?.scrollIntoView({ block: "start" }),
        );
      };
    }
    // Another scheme (mailto:, javascript:…) goes nowhere.
    if (/^[a-z][\w+.-]*:/i.test(href) || href.startsWith("//") || !editor) return null;
    const path = resolvePath(readme.file, decode(href.split(/[?#]/)[0]));
    return path ? () => openEditor.mutate({ site: site.name, path }) : null;
  };

  return (
    <Section
      title={t("readme")}
      aside={
        editor && (
          <Button size="xs" variant="ghost" onClick={() => openEditor.mutate({ site: site.name, path: readme.file })}>
            <BookOpen data-icon="inline-start" /> {t("Open {file}", { file: readme.file })}
          </Button>
        )
      }
    >
      <div ref={box} className="rounded-lg border bg-well/40 px-6 py-5 text-[13.5px] leading-relaxed" data-selectable>
        {readme.markdown ? (
          <Follow value={follow}>
            <div className="flex flex-col gap-3.5">
              <Blocks tokens={cut ? blocks.slice(0, preview) : blocks} />
            </div>
          </Follow>
        ) : (
          <pre className="max-h-[32rem] overflow-auto font-mono text-[12px] whitespace-pre-wrap">{readme.text}</pre>
        )}
        {(cut || (all && preview < blocks.length)) && (
          <div className="mt-4 border-t border-dashed pt-3">
            <Button size="xs" variant="outline" onClick={() => setAll(!all)}>
              {cut ? t("Show all") : t("Show less")}
            </Button>
          </div>
        )}
        {readme.truncated && !cut && (
          <p className="mt-3 text-[12px] text-muted-foreground">{t("The file goes on: open it to read the rest.")}</p>
        )}
      </div>
    </Section>
  );
}

const shows = (token: Token) =>
  token.type !== "space" && token.type !== "def" && !(token.type === "html" && !htmlHasText(token.raw));

function decode(text: string) {
  try {
    return decodeURIComponent(text);
  } catch {
    return text;
  }
}

/** `../LICENSE` seen from `docs/README.md`; null when it leaves the project. */
function resolvePath(from: string, to: string): string | null {
  const parts = to.startsWith("/") ? [] : from.split("/").slice(0, -1);
  for (const part of to.split("/")) {
    if (!part || part === ".") continue;
    if (part !== "..") parts.push(part);
    else if (parts.pop() === undefined) return null;
  }
  return parts.join("/") || null;
}

/** The id GitHub gives a heading. */
const anchor = (text: string) =>
  plain(text)
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, "")
    .trim()
    .replace(/\s/g, "-");

const parse = (html: string) => new DOMParser().parseFromString(html, "text/html").body;
const htmlHasText = (html: string) => {
  const body = parse(html);
  return !!body.textContent?.trim() || !!body.querySelector("img[alt]:not([alt=''])");
};
/** Markdown's text with its entities (`&copy;`) resolved. */
const plain = (text: string) =>
  /&\w+;|&#/.test(text) ? (parse(text.replace(/</g, "&lt;")).textContent ?? text) : text;

function Blocks({ tokens }: { tokens: Token[] }) {
  return tokens.map((token, i) => <Block key={i} token={token as MarkedToken} />);
}

const HEADING = [
  "text-[20px] font-semibold tracking-[-0.015em]",
  "mt-2 border-b pb-1.5 text-[16.5px] font-semibold tracking-[-0.01em]",
  "mt-1 text-[14.5px] font-semibold",
  "text-[13.5px] font-semibold",
  "text-[13px] font-semibold text-muted-foreground",
  "text-[13px] font-medium text-muted-foreground",
];

function Heading({ depth, id, children }: { depth: number; id: string; children: ReactNode }) {
  // The page has its own h1 and h2.
  const Tag = `h${Math.min(6, depth + 2)}` as "h3";
  return (
    <Tag data-anchor={id} className={HEADING[depth - 1]}>
      {children}
    </Tag>
  );
}

function Block({ token }: { token: MarkedToken }) {
  switch (token.type) {
    case "heading":
      return (
        <Heading depth={token.depth} id={anchor(textOf(token.tokens))}>
          <Inline tokens={token.tokens} />
        </Heading>
      );
    case "paragraph":
      return (
        <p>
          <Inline tokens={token.tokens} />
        </p>
      );
    case "text":
      return <div>{token.tokens ? <Inline tokens={token.tokens} /> : plain(token.text)}</div>;
    case "code":
      return <CodeBlock text={token.text} lang={token.lang?.split(/\s/)[0]} />;
    case "blockquote":
      return <Quote token={token} />;
    case "list":
      return <List token={token} />;
    case "table":
      return <DataTable token={token} />;
    case "hr":
      return <hr className="border-dashed" />;
    case "html":
      return <Html html={token.raw} />;
    case "space":
    case "def":
      return null;
    default:
      return <Inline tokens={[token]} />;
  }
}

function CodeBlock({ text, lang }: { text: string; lang?: string }) {
  return (
    <div className="group/code relative overflow-hidden rounded-md border bg-well">
      <pre className="overflow-x-auto px-3.5 py-2.5 font-mono text-[12px] leading-relaxed" tabIndex={0}>
        {text}
      </pre>
      <span className="absolute top-1 right-1 flex items-center gap-1.5 rounded bg-well pl-1.5">
        {lang && <span className="font-mono text-[10.5px] text-muted-foreground">{lang}</span>}
        <Button size="icon-xs" variant="ghost" aria-label={t("Copy")} onClick={() => copyText(text)}>
          <Copy />
        </Button>
      </span>
    </div>
  );
}

const ALERT: Record<string, { label: string; border: string; text: string }> = {
  NOTE: { label: t("Note"), border: "border-signal/60", text: "text-signal" },
  TIP: { label: t("Tip"), border: "border-phosphor/60", text: "text-phosphor" },
  IMPORTANT: { label: t("Important"), border: "border-ember/60", text: "text-ember" },
  WARNING: { label: t("Warning"), border: "border-amber/60", text: "text-amber" },
  CAUTION: { label: t("Caution"), border: "border-destructive/60", text: "text-destructive" },
};

/** Quotes, and GitHub's `> [!NOTE]` boxes. */
function Quote({ token }: { token: Tokens.Blockquote }) {
  const kind = /^\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*/.exec(token.text);
  const alert = kind ? ALERT[kind[1]] : null;
  const tokens = kind ? marked.lexer(token.text.slice(kind[0].length)) : token.tokens;
  return (
    <blockquote className={cn("flex flex-col gap-2 border-l-2 pl-4", alert ? alert.border : "text-muted-foreground")}>
      {alert && <span className={cn("text-[12px] font-semibold", alert.text)}>{alert.label}</span>}
      <Blocks tokens={tokens} />
    </blockquote>
  );
}

function List({ token }: { token: Tokens.List }) {
  const Tag = token.ordered ? "ol" : "ul";
  const tasks = token.items.some((item) => item.task);
  return (
    <Tag
      start={token.ordered && token.start !== "" ? token.start : undefined}
      className={cn(
        "flex flex-col gap-1 marker:text-ember/70",
        tasks ? "list-none" : token.ordered ? "list-decimal pl-6" : "list-disc pl-5",
      )}
    >
      {token.items.map((item, i) => (
        <li key={i} className={cn("pl-0.5", item.task && "flex gap-2.5")}>
          {item.task && (
            <span
              role="img"
              aria-label={item.checked ? t("done") : t("to do")}
              className={cn(
                "mt-[5px] size-3 shrink-0 rounded-[3px] border",
                item.checked && "border-phosphor bg-phosphor",
              )}
            />
          )}
          <div className="flex min-w-0 flex-col gap-1.5">
            <Blocks tokens={item.tokens.filter((x) => x.type !== "checkbox" && x.type !== "space")} />
          </div>
        </li>
      ))}
    </Tag>
  );
}

function DataTable({ token }: { token: Tokens.Table }) {
  const cell = "border-b px-3 py-1.5 align-top";
  return (
    <div className="overflow-x-auto rounded-md border" tabIndex={0} role="group" aria-label={t("Table")}>
      <table className="w-full border-collapse text-[12.5px]">
        <thead className="bg-well text-left text-muted-foreground">
          <tr>
            {token.header.map((h, i) => (
              <th key={i} className={cn(cell, "font-medium")} style={{ textAlign: h.align ?? undefined }}>
                <Inline tokens={h.tokens} />
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="[&_tr:last-child_td]:border-b-0">
          {token.rows.map((row, i) => (
            <tr key={i}>
              {row.map((c, j) => (
                <td key={j} className={cell} style={{ textAlign: c.align ?? undefined }}>
                  <Inline tokens={c.tokens} />
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function textOf(tokens: Token[] = []): string {
  return tokens.map((x) => ("tokens" in x && x.tokens ? textOf(x.tokens) : "text" in x ? x.text : "")).join("");
}

function Inline({ tokens = [] }: { tokens?: Token[] }) {
  return tokens.map((token, i) => <Span key={i} token={token as MarkedToken} />);
}

const CODE = "rounded bg-foreground/7 px-1 py-px font-mono text-[0.9em]";

function Span({ token }: { token: MarkedToken }): ReactNode {
  switch (token.type) {
    case "text":
      return token.tokens ? <Inline tokens={token.tokens} /> : plain(token.text);
    case "escape":
      return plain(token.text);
    case "strong":
      return (
        <strong className="font-semibold">
          <Inline tokens={token.tokens} />
        </strong>
      );
    case "em":
      return (
        <em>
          <Inline tokens={token.tokens} />
        </em>
      );
    case "del":
      return (
        <del className="text-muted-foreground">
          <Inline tokens={token.tokens} />
        </del>
      );
    case "codespan":
      return <code className={CODE}>{token.text}</code>;
    case "br":
      return <br />;
    case "link":
      return (
        <Anchor href={token.href}>
          <Inline tokens={token.tokens} />
        </Anchor>
      );
    case "image":
      return <Picture alt={plain(token.text)} />;
    case "html":
      return /^<br\b/i.test(token.raw) ? <br /> : /^<img\b/i.test(token.raw) ? <Html html={token.raw} /> : null;
    default:
      return "text" in token ? plain(token.text) : null;
  }
}

function Anchor({ href, children }: { href: string; children: ReactNode }) {
  const go = useContext(Follow)(href);
  if (!go) return <span title={href}>{children}</span>;
  return (
    <a
      href={href}
      title={href}
      onClick={(e) => {
        e.preventDefault();
        go();
      }}
      onAuxClick={(e) => e.preventDefault()}
      className="text-ember underline decoration-ember/40 underline-offset-4 hover:decoration-ember"
    >
      {children}
    </a>
  );
}

function Picture({ alt }: { alt: string }) {
  if (!alt.trim()) return null;
  return (
    <span className="mr-1 inline-flex max-w-full items-center gap-1 rounded border bg-background px-1.5 py-px align-middle font-mono text-[11px] text-muted-foreground">
      <ImageIcon className="size-3 shrink-0" aria-hidden />
      <span className="truncate">{alt}</span>
    </span>
  );
}

const BLOCK = new Set([
  "P",
  "DIV",
  "CENTER",
  "SECTION",
  "TABLE",
  "TBODY",
  "THEAD",
  "TR",
  "DETAILS",
  "FIGURE",
  "PICTURE",
]);

/** What READMEs write as HTML (a centered header with badges, mostly). */
function Html({ html }: { html: string }) {
  return <Fragment>{[...parse(html).childNodes].map(fromDom)}</Fragment>;
}

function fromDom(node: Node, key: number): ReactNode {
  if (node.nodeType === Node.TEXT_NODE) return node.textContent;
  if (!(node instanceof HTMLElement)) return null;
  const children = [...node.childNodes].map(fromDom);
  const tag = node.tagName;
  if (/^(SCRIPT|STYLE|IFRAME|OBJECT|TEMPLATE|SVG)$/.test(tag)) return null;
  if (tag === "BR") return <br key={key} />;
  if (tag === "IMG") return <Picture key={key} alt={node.getAttribute("alt") ?? ""} />;
  if (/^H[1-6]$/.test(tag)) {
    return (
      <Heading key={key} depth={Number(tag[1])} id={anchor(node.textContent ?? "")}>
        {children}
      </Heading>
    );
  }
  if (tag === "A") {
    return (
      <Anchor key={key} href={node.getAttribute("href") ?? ""}>
        {children}
      </Anchor>
    );
  }
  if (tag === "B" || tag === "STRONG" || tag === "SUMMARY") {
    return (
      <strong key={key} className="font-semibold">
        {children}
      </strong>
    );
  }
  if (tag === "PRE") return <CodeBlock key={key} text={node.textContent ?? ""} />;
  if (tag === "CODE" || tag === "KBD") {
    return (
      <code key={key} className={CODE}>
        {children}
      </code>
    );
  }
  if (tag === "UL" || tag === "OL") {
    return (
      <ul key={key} className="list-disc pl-5 marker:text-ember/70">
        {children}
      </ul>
    );
  }
  if (tag === "LI") return <li key={key}>{children}</li>;
  if (BLOCK.has(tag))
    return node.textContent?.trim() || node.querySelector("img[alt]") ? <div key={key}>{children}</div> : null;
  return <Fragment key={key}>{children}</Fragment>;
}
