import { expect, test, describe } from "bun:test";
import { parse } from "../src/parser.js";

describe("Plaintext parsing", () => {
    test("single word", () => {
        const ast = parse("hello");
        expect(ast.children).toEqual([{ type: "text", value: "hello" }]);
    });

    test("multiple words with spaces", () => {
        const ast = parse("hello world from parsley");
        expect(ast.children).toEqual([{ type: "text", value: "hello world from parsley" }]);
    });

    test("numbers and punctuation", () => {
        const ast = parse("hello, world! 123.");
        expect(ast.children).toEqual([{ type: "text", value: "hello, world! 123." }]);
    });

    test("unmatched special characters (fallback to text)", () => {
        const ast = parse("hello * world");
        expect(ast.children).toEqual([{ type: "text", value: "hello * world" }]);
    });
});
