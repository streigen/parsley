import { StrikethroughNode } from "../ast.js";
import { ParserRule, ParserContext, ParseChildrenFunction } from "../types.js";

const strikethroughRegex = /\~(.+?)\~/y;
export const strikethroughRule: ParserRule = {
    startingCharacters: ['~'],
    match: (context: ParserContext) => {
        strikethroughRegex.lastIndex = context.cursor;
        return strikethroughRegex.exec(context.text);
    },
    parse: (context: ParserContext, matchData: RegExpExecArray, parseChildren: ParseChildrenFunction): StrikethroughNode => {
        const fullMatchLength = matchData[0].length;
        const content = matchData[1];
        context.cursor += fullMatchLength;
        return {
            type: "strikethrough",
            children: parseChildren(content)
        };
    }
};