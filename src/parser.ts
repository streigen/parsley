import {
    ASTNode,
    RootNode,
} from "./ast.js";

import { ParserContext, ParserRule } from "./types.js";
import { rules } from "./rules/index.js";

// Pre-compute the mapping of starting characters to their applicable rules
const ruleMap = new Map<string, ParserRule[]>();
for (const rule of rules) {
    for (const char of rule.startingCharacters) {
        if (!ruleMap.has(char)) {
            ruleMap.set(char, []);
        }
        ruleMap.get(char)!.push(rule);
    }
}

export function parse(rawText: string): RootNode {
    return {
        type: "root",
        children: parseChildren(rawText)
    };
}

export function parseChildren(text: string): ASTNode[] {
    const context: ParserContext = { text, cursor: 0 };
    const nodes: ASTNode[] = [];
    let plainTextBuffer = "";

    const flushTextBuffer = () => {
        if (plainTextBuffer.length > 0) {
            nodes.push({ type: "text", value: plainTextBuffer });
            plainTextBuffer = "";
        }
    };

    while (context.cursor < context.text.length) {
        const char = context.text[context.cursor];
        const possibleRules = ruleMap.get(char);

        // Fast-path: If the character doesn't start any rule, it's plain text
        if (!possibleRules) {
            plainTextBuffer += char;
            context.cursor++;
            continue;
        }

        let ruleMatched = false;

        // Only check the rules that actually care about this character
        for (const rule of possibleRules) {
            const matchData = rule.match(context);

            if (matchData) {
                // Flush the accumulated plain text first
                flushTextBuffer();

                // Parse the special node
                const newNode = rule.parse(context, matchData, parseChildren);
                nodes.push(newNode);

                ruleMatched = true;
                break;
            }
        }

        // If rules were checked but none matched, fallback to plain text
        if (!ruleMatched) {
            plainTextBuffer += char;
            context.cursor++;
        }
    }

    // Flush any remaining plain text at the end
    flushTextBuffer();
    return nodes;
}