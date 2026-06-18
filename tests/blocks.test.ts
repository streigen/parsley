import { expect, test, describe } from "bun:test";
import { parse } from "../src/parser.js";

describe("Block Elements", () => {
    test("line break", () => {
        const ast = parse("hello\nworld");
        expect(ast.children).toEqual([
            { type: "text", value: "hello" },
            { type: "line_break" },
            { type: "text", value: "world" }
        ]);
    });

    test("ordered list single item", () => {
        const ast = parse("1. hello");
        expect(ast.children).toEqual([{
            type: "ordered_list",
            children: [
                { type: "list_item", children: [{ type: "text", value: "hello" }] }
            ]
        }]);
    });

    test("ordered list multiple items", () => {
        const ast = parse("1. hello\n2. world");
        expect(ast.children).toEqual([{
            type: "ordered_list",
            children: [
                { type: "list_item", children: [{ type: "text", value: "hello" }] },
                { type: "list_item", children: [{ type: "text", value: "world" }] }
            ]
        }]);
    });

    test("unordered list single item", () => {
        const ast = parse("- hello");
        expect(ast.children).toEqual([{
            type: "unordered_list",
            children: [
                { type: "list_item", children: [{ type: "text", value: "hello" }] }
            ]
        }]);
    });

    test("unordered list multiple items", () => {
        const ast = parse("- hello\n- world");
        expect(ast.children).toEqual([{
            type: "unordered_list",
            children: [
                { type: "list_item", children: [{ type: "text", value: "hello" }] },
                { type: "list_item", children: [{ type: "text", value: "world" }] }
            ]
        }]);
    });
});
