from operator import itemgetter
from typing import Any

import requests

from odoo import _, api, fields, models
from odoo.exceptions import UserError

TIMEOUT_SECONDS = 60
CATALOGS = (
    'Country',
    'Event',
    'Municipality',
    'PaymentForm',
    'PaymentMethod',
    'ReferencePrice',
    'Tax',
    'TypeCurrency',
    'TypeDocumentIdentification',
    'TypeGenerationTransmition',
    'TypeItemIdentification',
    'TypeLiability',
    'TypeOrganization',
    'TypeRegime',
    'TypeRejection',
    'UnitMeasure',
)


def lowest_id_per_code(records: list[dict[str, Any]]) -> dict[str, int]:
    return {str(record['code']): record['id'] for record in sorted(records, key=itemgetter('id'), reverse=True)}


def error_message(content: dict[str, Any]) -> str:
    return '\n'.join(str(part) for part in (content.get('message'), content.get('error')) if part)


class ResCompany(models.Model):
    _inherit = 'res.company'

    l10n_co_apidian_url = fields.Char(string="DIAN API URL", help="Base URL of the API, ending in /api/ubl2.1.")
    l10n_co_apidian_token = fields.Char(string="DIAN API Token", groups='base.group_system')

    def _l10n_co_apidian_request(self, method: str, path: str, payload: dict[str, Any] | None = None) -> dict[str, Any]:
        self.ensure_one()
        try:
            response = requests.request(
                method,
                f"{self.l10n_co_apidian_url.rstrip('/')}/{path}",
                json=payload,
                headers={
                    'Accept': 'application/json',
                    'Authorization': f'Bearer {self.sudo().l10n_co_apidian_token}',
                },
                timeout=TIMEOUT_SECONDS,
            )
        except requests.RequestException as error:
            raise UserError(_("The DIAN API could not be reached: %s", error)) from error
        try:
            content = response.json()
        except requests.JSONDecodeError:
            content = {'message': response.text}
        if not response.ok or content.get('success') is False:
            raise UserError(error_message(content))
        return content

    @api.ormcache('self.l10n_co_apidian_url')
    def _l10n_co_apidian_catalogs(self) -> dict[str, dict[str, int]]:
        listing = self._l10n_co_apidian_request('GET', f"listing?models={','.join(CATALOGS)}")
        return {catalog: lowest_id_per_code(records) for catalog, records in listing.items()}

    def _l10n_co_apidian_id(self, catalog: str, code: str) -> int:
        codes = self._l10n_co_apidian_catalogs()[catalog]
        if code not in codes:
            raise UserError(_("The DIAN catalog %(catalog)s has no code %(code)s.", catalog=catalog, code=code))
        return codes[code]
