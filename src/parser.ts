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

export function parse(markdown: string): RootNode {
    const root: RootNode = { type: "root", children: [] };

    return root;
}