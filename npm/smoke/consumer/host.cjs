const engine = require("dian-engine");
const pdf = require("dian-pdf");
const { run } = require("./scenario.js");

run(engine, pdf).then((output) => console.log(JSON.stringify(output)));
