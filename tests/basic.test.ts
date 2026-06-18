import { expect, test, describe } from "bun:test";
import { parse } from "../src/parser.js";

describe("Basic Marks", () => {
    test("bold", () => {
        const ast = parse("**hello**");
        expect(ast.children).toEqual([{ type: "bold", children: [{ type: "text", value: "hello" }] }]);
    });

    test("italic", () => {
        const ast = parse("*hello*");
        expect(ast.children).toEqual([{ type: "italic", children: [{ type: "text", value: "hello" }] }]);
    });

    test("underline", () => {
        const ast = parse("__hello__");
        expect(ast.children).toEqual([{ type: "underline", children: [{ type: "text", value: "hello" }] }]);
    });

    test("strikethrough", () => {
        const ast = parse("~~hello~~");
        expect(ast.children).toEqual([{ type: "strikethrough", children: [{ type: "text", value: "hello" }] }]);
    });

    test("code", () => {
        const ast = parse("`hello`");
        expect(ast.children).toEqual([{ type: "code", value: "hello" }]);
    });

    test("spoiler", () => {
        const ast = parse("||hello||");
        expect(ast.children).toEqual([{ type: "spoiler", children: [{ type: "text", value: "hello" }] }]);
    });
    
    test("escape", () => {
        const ast = parse("\\*hello");
        expect(ast.children).toEqual([
            { type: "escape", character: "*" } as any,
            { type: "text", value: "hello" }
        ]);
    });
});
