import * as engine from "dian-engine";
import * as pdf from "dian-pdf";
import { run } from "./scenario.js";

console.log(JSON.stringify(await run(engine, pdf)));
