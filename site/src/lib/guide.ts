// docs/user-guide.md from the release's tag, so it describes the app the download installs, not
// features merged since. Its screenshots come from the same tag.
import { Marked } from "marked";
import { pngSize } from "./pictures";
import { repoUrl, tag } from "./release";
import { atTag } from "./repo";

/** GitHub's heading anchors, so links into the guide keep working on both sites. */
const slug = (text: string) =>
  text
    .toLowerCase()
    .replace(/[^\w\- ]/g, "")
    .replace(/ /g, "-");

const source = () => atTag("docs/user-guide.md").toString("utf8").replace(/\r\n/g, "\n");

/** The guide as `{ intro, contents, html, images }`: the paragraph under its title, its sections, and one card for each. */
export function renderGuide() {
  const images = new Map<string, Buffer>();
  const guide = new Marked({
    walkTokens(token) {
      if (token.type === "image") {
        const name = token.href.replace(/^images\//, "");
        images.set(name, atTag(`docs/images/${name}`));
        token.href = `/images/${name}`;
      } else if (token.type === "link" && !/^(https?:|#|mailto:)/.test(token.href)) {
        // Only the guide is published here, so links to the other docs go to that tag on GitHub.
        const [file, hash] = token.href.split("#");
        token.href = file === "user-guide.md" ? `#${hash}` : `${repoUrl}/blob/${tag}/docs/${token.href}`;
      }
    },
    renderer: {
      heading({ tokens, depth, text }) {
        return `<h${depth} id="${slug(text)}">${this.parser.parseInline(tokens)}</h${depth}>\n`;
      },
    },
  });

  const [title, ...sections] = source().split(/^(?=## )/m);
  const intro = title.replace(/^# .*\n/, "").trim();
  let html = sections.map((section) => `<section class="guide-part">\n${guide.parse(section)}</section>`).join("\n");
  for (const [name, png] of images) {
    const { width, height } = pngSize(png);
    html = html.replaceAll(`src="/images/${name}"`, `src="/images/${name}" width="${width}" height="${height}" loading="lazy"`);
  }
  const contents = sections.map((section) => {
    const heading = section.match(/^## (.*)/)![1];
    return { heading, id: slug(heading) };
  });
  return { intro: guide.parseInline(intro) as string, contents, html, images };
}
