import { expect, test, describe } from "bun:test";
import { parse } from "../src/parser.js";

describe("Combinations", () => {
    test("plaintext + bold", () => {
        const ast = parse("hello **world**");
        expect(ast.children).toEqual([
            { type: "text", value: "hello " },
            { type: "bold", children: [{ type: "text", value: "world" }] }
        ]);
    });

    test("bold + plaintext", () => {
        const ast = parse("**hello** world");
        expect(ast.children).toEqual([
            { type: "bold", children: [{ type: "text", value: "hello" }] },
            { type: "text", value: " world" }
        ]);
    });

    test("plaintext + bold + plaintext", () => {
        const ast = parse("hello **beautiful** world");
        expect(ast.children).toEqual([
            { type: "text", value: "hello " },
            { type: "bold", children: [{ type: "text", value: "beautiful" }] },
            { type: "text", value: " world" }
        ]);
    });

    test("sequential basic marks (bold, italic, code)", () => {
        const ast = parse("**bold***italic*`code`");
        expect(ast.children).toEqual([
            { type: "bold", children: [{ type: "text", value: "bold" }] },
            { type: "italic", children: [{ type: "text", value: "italic" }] },
            { type: "code", value: "code" }
        ]);
    });

    test("nested marks: italic inside bold", () => {
        const ast = parse("**bold *italic* bold**");
        expect(ast.children).toEqual([{
            type: "bold",
            children: [
                { type: "text", value: "bold " },
                { type: "italic", children: [{ type: "text", value: "italic" }] },
                { type: "text", value: " bold" }
            ]
        }]);
    });

    test("nested marks: bold inside italic", () => {
        const ast = parse("*italic **bold** italic*");
        expect(ast.children).toEqual([{
            type: "italic",
            children: [
                { type: "text", value: "italic " },
                { type: "bold", children: [{ type: "text", value: "bold" }] },
                { type: "text", value: " italic" }
            ]
        }]);
    });

    test("nested marks: strikethrough inside bold", () => {
        const ast = parse("**~~strike~~**");
        expect(ast.children).toEqual([{
            type: "bold",
            children: [
                { type: "strikethrough", children: [{ type: "text", value: "strike" }] }
            ]
        }]);
    });

    test("link containing bold text", () => {
        const ast = parse("[**bold link**](https://example.com)");
        expect(ast.children).toEqual([{
            type: "link",
            url: "https://example.com",
            children: [
                { type: "bold", children: [{ type: "text", value: "bold link" }] }
            ]
        } as any]);
    });

    test("list item containing code and bold", () => {
        const ast = parse("- **bold** and `code`");
        expect(ast.children).toEqual([{
            type: "unordered_list",
            children: [{
                type: "list_item",
                children: [
                    { type: "bold", children: [{ type: "text", value: "bold" }] },
                    { type: "text", value: " and " },
                    { type: "code", value: "code" }
                ]
            }]
        }]);
    });

    test("mention adjacent to plain text", () => {
        const ast = parse("hello @user!");
        expect(ast.children).toEqual([
            { type: "text", value: "hello " },
            { type: "mention", value: "user" },
            { type: "text", value: "!" }
        ]);
    });
});
