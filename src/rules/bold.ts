import { BoldNode } from "../ast.js";
import { ParserRule, ParserContext, ParseChildrenFunction } from "../types.js";

// Regex will only attempt to match exactly at the regex.lastIndex provided
const boldRegex = /\*\*(.+?)\*\*/y;

export const boldRule: ParserRule = {
    startingCharacters: ['*'],
    match: (context: ParserContext) => {
        boldRegex.lastIndex = context.cursor;

        return boldRegex.exec(context.text);
    },

    parse: (context: ParserContext, matchData: RegExpExecArray, parseChildren: ParseChildrenFunction): BoldNode => {
        const fullMatchLength = matchData[0].length;
        const content = matchData[1];

        context.cursor += fullMatchLength;

        return {
            type: "bold",
            children: parseChildren(content)
        };
    }
};