#!/bin/sh
set -eu

rm -f artifacts/odoo.xml
dropdb --if-exists --host=test-db --username=odoo test
python3 -m coverage run --rcfile=odoo/.coveragerc /usr/bin/odoo \
  --db_host=test-db \
  --database=test \
  --db-filter=^test$ \
  --init=l10n_co_apidian,l10n_co_apidian_pos \
  --test-tags=/l10n_co_apidian,/l10n_co_apidian_pos \
  --log-level=test
python3 -m coverage xml --rcfile=odoo/.coveragerc -o artifacts/odoo.xml
python3 -m coverage report --rcfile=odoo/.coveragerc
