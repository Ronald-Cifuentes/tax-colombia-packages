#!/bin/sh
set -eu

secret="${ODOO_ADMIN_PASSWORD_FILE:?must name the file that holds the Odoo admin password}"
if [ ! -s "$secret" ]; then
  echo "odoo-init: the admin password secret $secret is missing or empty" >&2
  exit 1
fi

odoo --stop-after-init --no-http
odoo shell <<'PYTHON'
import os

with open(os.environ['ODOO_ADMIN_PASSWORD_FILE'], encoding='utf-8') as secret:
    env.ref('base.user_admin').password = secret.read().rstrip('\n')
env.cr.commit()
PYTHON
