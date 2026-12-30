/** Text to insert into Markdown. */
export interface Snippet {
  text: string;
  /** Part of `text` to select after inserting. */
  placeholder: string;
  /** Whether the text needs blank lines around it. */
  isBlock: boolean;
}

export const BLOCK_SNIPPET: Snippet = {
  text: "# Heading\n\nText",
  placeholder: "Heading",
  isBlock: true,
};

export const CALLOUT_SNIPPET: Snippet = {
  text: "> [!NOTE]\n> Text",
  placeholder: "Text",
  isBlock: true,
};

export const TABLE_SNIPPET: Snippet = {
  text: "| Name | Value |\n| --- | --- |\n| Text | Text |",
  placeholder: "Name",
  isBlock: true,
};

/** Creates a link around the selected text. */
export function linkSnippet(selectedText: string): Snippet {
  return {
    text: `[${selectedText || "text"}](https://)`,
    placeholder: selectedText ? "https://" : "text",
    isBlock: false,
  };
}

/** Creates an image that refers to an uploaded asset. */
export function imageSnippet(assetId: string): Snippet {
  return { text: `![Description](asset:${assetId})`, placeholder: "Description", isBlock: true };
}

interface Edit {
  value: string;
  selectionStart: number;
  selectionEnd: number;
}

/** Inserts a snippet between two pieces of text. */
export function insertSnippet(before: string, snippet: Snippet, after: string): Edit {
  let lead = "";
  let trail = "";
  if (snippet.isBlock) {
    const newlinesBefore = /\n*$/.exec(before)![0].length;
    const newlinesAfter = /^\n*/.exec(after)![0].length;
    if (before !== "") lead = "\n".repeat(Math.max(0, 2 - newlinesBefore));
    if (after !== "") trail = "\n".repeat(Math.max(0, 2 - newlinesAfter));
  }

  const selectionStart =
    before.length + lead.length + snippet.text.lastIndexOf(snippet.placeholder);
  return {
    value: before + lead + snippet.text + trail + after,
    selectionStart,
    selectionEnd: selectionStart + snippet.placeholder.length,
  };
}
