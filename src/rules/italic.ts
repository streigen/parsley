import { ItalicNode } from '../ast.js';
import { ParserRule, ParserContext, ParseChildrenFunction } from '../types.js';

const italicRegex = /\*(.+?)\*/y;

export const italicRule: ParserRule = {
    startingCharacters: ['*'],
    match: (context: ParserContext) => {
        italicRegex.lastIndex = context.cursor;

        return italicRegex.exec(context.text);
    },

    parse: (context: ParserContext, matchData: RegExpExecArray, parseChildren: ParseChildrenFunction): ItalicNode => {
        const fullMatchLength = matchData[0].length;
        const content = matchData[1];

        context.cursor += fullMatchLength;

        return {
            type: "italic",
            children: parseChildren(content)
        };
    }
};