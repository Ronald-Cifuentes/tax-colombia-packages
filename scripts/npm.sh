#!/bin/sh
set -eu

rm -f artifacts/npm.lcov artifacts/*.tgz
cd npm
npm audit
npm audit signatures
npm run lint
npm run build
npm test
npm run smoke
npm pack ./dian-engine ./dian-pdf --pack-destination ../artifacts
