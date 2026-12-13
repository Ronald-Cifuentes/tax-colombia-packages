from odoo import fields, models


class PosConfig(models.Model):
    _inherit = 'pos.config'

    l10n_co_apidian_sequence_id = fields.Many2one(
        'ir.sequence',
        string="DIAN POS Numbering",
        help="Prefix and consecutive authorized by the DIAN resolution for the electronic POS documents; "
             "use a no-gap sequence.",
    )
    l10n_co_apidian_refund_sequence_id = fields.Many2one(
        'ir.sequence',
        string="DIAN Adjustment Numbering",
        help="Prefix and consecutive of the adjustment notes issued for refunds of electronic POS documents; "
             "use a no-gap sequence.",
    )
