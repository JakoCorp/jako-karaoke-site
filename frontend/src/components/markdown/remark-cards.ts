import type { Parent, Root, RootContent } from "mdast";

interface Card extends Parent {
  type: "card";
  children: RootContent[];
}

declare module "mdast" {
  interface RootContentMap {
    card: Card;
  }
}

function createCard(node: RootContent): Card {
  return {
    type: "card",
    data: { hName: "section", hProperties: { className: ["markdown-card"] } },
    children: [node],
  };
}

/** Remark plugin that starts a new card on every first level heading. */
export function remarkCards() {
  return (tree: Root) => {
    const cards: Card[] = [];
    for (const node of tree.children) {
      const current = cards.at(-1);
      const isCardHeading = node.type === "heading" && node.depth === 1;
      if (current === undefined || isCardHeading) {
        cards.push(createCard(node));
      } else {
        current.children.push(node);
      }
    }
    tree.children = cards;
  };
}
