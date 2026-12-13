from odoo import _, api, fields, models
from odoo.exceptions import ValidationError

PERCENTAGE_TYPES = ('percent', 'division')
PER_UNIT_TYPES = ('fixed',)
PER_UNIT_TAXES = ('02', '22', '32', '33', '34', '36')
DIAN_TAXES = [
    ('01', "IVA"),
    ('02', "IC"),
    ('03', "ICA"),
    ('04', "INC"),
    ('05', "ReteIVA"),
    ('06', "ReteRenta"),
    ('07', "ReteICA"),
    ('08', "IC Porcentual"),
    ('20', "FtoHorticultura"),
    ('21', "Timbre"),
    ('22', "INC Bolsas"),
    ('23', "INCarbono"),
    ('24', "INCombustibles"),
    ('25', "Sobretasa Combustibles"),
    ('26', "Sordicom"),
    ('30', "IC Datos"),
    ('32', "ICL"),
    ('33', "INPP"),
    ('34', "IBUA"),
    ('35', "ICUI"),
    ('36', "ADV"),
    ('ZA', "IVA e INC"),
]


class AccountTax(models.Model):
    _inherit = 'account.tax'

    l10n_co_apidian_code = fields.Selection(
        DIAN_TAXES,
        string="DIAN Tax",
        help="Tax scheme reported to the DIAN. Taxes without it are left out of electronic documents. "
             "Per-unit schemes such as INC Bolsas need fixed-amount taxes; the others need percentages.",
    )

    @api.constrains('l10n_co_apidian_code', 'amount_type')
    def _check_l10n_co_apidian_code(self):
        for tax in self.filtered('l10n_co_apidian_code'):
            allowed = PER_UNIT_TYPES if tax.l10n_co_apidian_code in PER_UNIT_TAXES else PERCENTAGE_TYPES
            if tax.amount_type not in allowed:
                raise ValidationError(_("The DIAN tax %s does not match the computation of the tax.", tax.name))
