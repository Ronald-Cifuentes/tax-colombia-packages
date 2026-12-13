import js from "@eslint/js";
import sonarjs from "eslint-plugin-sonarjs";
import globals from "globals";

export default [
  { ignores: ["*/dist/"] },
  js.configs.recommended,
  sonarjs.configs.recommended,
  { languageOptions: { globals: { ...globals.browser, ...globals.node } } },
];
