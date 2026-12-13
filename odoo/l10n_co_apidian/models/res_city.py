from odoo import fields, models


class ResCity(models.Model):
    _inherit = 'res.city'

    l10n_co_apidian_code = fields.Char(string="DANE Code", help="Municipality code of the DANE DIVIPOLA.")
