from odoo import fields, models


class ResConfigSettings(models.TransientModel):
    _inherit = 'res.config.settings'

    l10n_co_apidian_url = fields.Char(related='company_id.l10n_co_apidian_url', readonly=False)
    l10n_co_apidian_token = fields.Char(
        related='company_id.l10n_co_apidian_token',
        readonly=False,
        groups='base.group_system',
    )
