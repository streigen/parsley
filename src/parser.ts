import {
    ASTNode,
    RootNode,
    TextNode,
    BoldNode,
    ItalicNode,
    UnderlineNode,
    StrikethroughNode,
    SpoilerNode,
    LinkNode,
    MentionNode,
    CodeNode,
    OrderedListNode,
    UnorderedListNode,
    ListItemNode,
    LineBreakNode
} from "./ast.js";

import { ParserContext } from "./types.js";


export function parse(rawText: string): RootNode {
    const root: RootNode = { type: "root", children: [] };
    const context: ParserContext = { text: rawText, cursor: 0 };

    while (context.cursor < context.text.length) {

    }

    return root;
}