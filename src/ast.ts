export type NodeType =
    | 'root'
    | 'text'
    | 'bold'
    | 'italic'
    | 'underline'
    | 'strikethrough'
    | 'link'
    | 'mention'
    | 'code'
    | 'spoiler'
    | 'ordered_list'
    | 'unordered_list'
    | 'list_item'
    | 'line_break'
    | 'escape';

export interface ASTNode {
    type: NodeType;
    children?: ASTNode[];
    value?: string;
}

export interface RootNode extends ASTNode {
    type: 'root';
    children: ASTNode[];
}

export interface TextNode extends ASTNode {
    type: 'text';
    value: string;
}

export interface BoldNode extends ASTNode {
    type: 'bold';
    children: ASTNode[];
}

export interface ItalicNode extends ASTNode {
    type: 'italic';
    children: ASTNode[];
}

export interface UnderlineNode extends ASTNode {
    type: 'underline';
    children: ASTNode[];
}

export interface StrikethroughNode extends ASTNode {
    type: 'strikethrough';
    children: ASTNode[];
}

export interface SpoilerNode extends ASTNode {
    type: 'spoiler';
    children: ASTNode[];
}

// Making LinkNode have url instead of just calling it value, so its easier to remember in the parser
export interface LinkNode extends ASTNode {
    type: 'link';
    url: string;
}

export interface MentionNode extends ASTNode {
    type: 'mention';
    value: string;
}

export interface CodeNode extends ASTNode {
    type: 'code';
    value: string;
}

export interface OrderedListNode extends ASTNode {
    type: 'ordered_list';
    children: ASTNode[];
}

export interface UnorderedListNode extends ASTNode {
    type: 'unordered_list';
    children: ASTNode[];
}

export interface ListItemNode extends ASTNode {
    type: 'list_item';
    children: ASTNode[];
}

export interface LineBreakNode extends ASTNode {
    type: 'line_break';
}

export interface EscapeNode extends ASTNode {
    type: 'escape';
    character: string;
}