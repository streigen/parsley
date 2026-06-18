import { UnderlineNode } from "../ast.js";
import { ParserRule, ParserContext, ParseChildrenFunction } from "../types.js";

// Regex will only attempt to match exactly at the regex.lastIndex provided
const underlineRegex = /\_\_(.+?)\_\_/y;

export const underlineRule: ParserRule = {
    startingCharacters: ['_'],
    match: (context: ParserContext) => {
        underlineRegex.lastIndex = context.cursor;

        return underlineRegex.exec(context.text);
    },

    parse: (context: ParserContext, matchData: RegExpExecArray, parseChildren: ParseChildrenFunction): UnderlineNode => {
        const fullMatchLength = matchData[0].length;
        const content = matchData[1];

        context.cursor += fullMatchLength;

        return {
            type: "underline",
            children: parseChildren(content)
        };
    }
};