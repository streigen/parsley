import { ParserRule } from "../types.js";
import { boldRule } from "./bold.js";
import { italicRule } from "./italic.js";
import { underlineRule } from "./underline.js";
import { strikethroughRule } from "./strikethrough.js";

export const rules: ParserRule[] = [
    boldRule,
    italicRule,
    underlineRule,
    strikethroughRule,
];
