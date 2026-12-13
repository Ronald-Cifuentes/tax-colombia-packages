import re
from typing import Any

from odoo import _, fields, models
from odoo.exceptions import UserError

NIT_CODE = '31'
COMPANY_ID = 'OTHER'
LEGAL_ENTITY = '1'
NATURAL_PERSON = '2'
NOT_ALPHANUMERIC = re.compile(r'[^\dA-Za-z]')
REGIMES = [
    ('48', "Responsible for VAT"),
    ('49', "Not responsible for VAT"),
]
TAX_SCHEMES = [
    ('01', "IVA"),
    ('04', "INC"),
    ('ZA', "IVA and INC"),
    ('ZZ', "Not applicable"),
]


class ResPartner(models.Model):
    _inherit = 'res.partner'

    l10n_co_apidian_responsibility_ids = fields.Many2many(
        'l10n_co_apidian.responsibility',
        string="DIAN Fiscal Responsibilities",
        help="Responsibilities of the RUT (box 53) reported in the TaxLevelCode of electronic documents.",
    )
    l10n_co_apidian_regime = fields.Selection(REGIMES, string="DIAN VAT Regime")
    l10n_co_apidian_tax_scheme = fields.Selection(TAX_SCHEMES, string="DIAN Tax Scheme")

    def _l10n_co_apidian_identification(self) -> tuple[str, str]:
        self.ensure_one()
        number = NOT_ALPHANUMERIC.sub('', self.l10n_co_dian_id_value or '')
        if self.l10n_co_dian_id_code == NIT_CODE:
            return number[:-1], number[-1:]
        return number, ''

    def _l10n_co_apidian_party(self, company: models.BaseModel) -> dict[str, Any]:
        partner = self.commercial_partner_id
        if not partner.l10n_co_dian_id_code:
            raise UserError(_("Set the identification of %s.", partner.display_name))
        number, check_digit = partner._l10n_co_apidian_identification()
        values = {
            'identification_number': number,
            'dv': check_digit,
            'type_document_identification_id': company._l10n_co_apidian_id(
                'TypeDocumentIdentification', partner.l10n_co_dian_id_code,
            ),
            'type_organization_id': company._l10n_co_apidian_id(
                'TypeOrganization', LEGAL_ENTITY if partner.is_company else NATURAL_PERSON,
            ),
            'type_liability_ids': [
                company._l10n_co_apidian_id('TypeLiability', code)
                for code in partner.l10n_co_apidian_responsibility_ids.mapped('code')
            ],
            'type_regime_id': partner.l10n_co_apidian_regime and company._l10n_co_apidian_id(
                'TypeRegime', partner.l10n_co_apidian_regime,
            ),
            'tax_id': partner.l10n_co_apidian_tax_scheme and company._l10n_co_apidian_id(
                'Tax', partner.l10n_co_apidian_tax_scheme,
            ),
            'name': partner.name,
            'phone': partner.phone,
            'address': ' '.join(filter(None, (partner.street, partner.street2))),
            'email': partner.email,
            'merchant_registration': (partner.additional_identifiers or {}).get(COMPANY_ID),
            'postal_zone_code': partner.zip,
            'municipality_name': partner.city,
            'state_name': partner.state_id.name,
        }
        if partner.country_id:
            values['country_id'] = company._l10n_co_apidian_id('Country', partner.country_code)
        if partner.city_id.l10n_co_apidian_code:
            values['municipality_id'] = company._l10n_co_apidian_id(
                'Municipality', partner.city_id.l10n_co_apidian_code,
            )
        return {key: value for key, value in values.items() if value}
