import type { Blockquote, Nodes, Root } from "mdast";

const MARKER_PATTERN = /^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\][ \t]*(?:\n|$)/i;

function convertToCallout(quote: Blockquote) {
  const paragraph = quote.children[0];
  if (paragraph?.type !== "paragraph") return;
  const text = paragraph.children[0];
  if (text?.type !== "text") return;
  const marker = MARKER_PATTERN.exec(text.value);
  if (marker === null) return;

  text.value = text.value.slice(marker[0].length);
  if (text.value === "") paragraph.children.shift();
  if (paragraph.children.length === 0) quote.children.shift();
  quote.data = { hName: "aside", hProperties: { dataCallout: marker[1]!.toLowerCase() } };
}

function visitQuotes(node: Nodes) {
  if (node.type === "blockquote") convertToCallout(node);
  if ("children" in node) node.children.forEach(visitQuotes);
}

/** Remark plugin that turns `> [!NOTE]` quotes into callouts. */
export function remarkCallouts() {
  return (tree: Root) => {
    visitQuotes(tree);
  };
}
