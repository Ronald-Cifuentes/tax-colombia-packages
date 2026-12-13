import * as engine from "dian-engine";
import * as pdf from "dian-pdf";
import { run } from "./scenario.js";

export default {
  fetch: async () => Response.json(await run(engine, pdf)),
};
