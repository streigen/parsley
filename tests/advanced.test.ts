import { expect, test, describe } from "bun:test";
import { parse } from "../src/parser.js";

describe("Advanced Marks", () => {
    test("link", () => {
        const ast = parse("[hello](https://example.com)");
        expect(ast.children).toEqual([{
            type: "link",
            url: "https://example.com",
            children: [{ type: "text", value: "hello" }]
        } as any]);
    });

    test("mention", () => {
        const ast = parse("@username");
        expect(ast.children).toEqual([{
            type: "mention",
            value: "username"
        }]);
    });
});
