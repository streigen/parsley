export interface ParserContext {
    text: string;
    cursor: number;
}

import { ASTNode } from "./ast.js";

export type ParseChildrenFunction = (text: string) => ASTNode[];

export interface ParserRule {
    startingCharacters: string[];
    match: (context: ParserContext) => RegExpExecArray | null;
    parse: (context: ParserContext, matchData: RegExpExecArray, parseChildren: ParseChildrenFunction) => ASTNode;
}
