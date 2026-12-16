import type { Dict } from "../index";
import { common } from "./common";
import { compare } from "./compare";
import { file } from "./file";
import { settings } from "./settings";

// Each area keeps its own file so translations stay next to their screen.
// Keys are the Korean source text (see ../index.ts).
export const en: Dict = { ...common, ...compare, ...file, ...settings };
