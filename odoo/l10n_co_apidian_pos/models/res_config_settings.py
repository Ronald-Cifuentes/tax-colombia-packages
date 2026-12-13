from odoo import fields, models


class ResConfigSettings(models.TransientModel):
    _inherit = 'res.config.settings'

    pos_l10n_co_apidian_sequence_id = fields.Many2one(
        related='pos_config_id.l10n_co_apidian_sequence_id',
        readonly=False,
    )
    pos_l10n_co_apidian_refund_sequence_id = fields.Many2one(
        related='pos_config_id.l10n_co_apidian_refund_sequence_id',
        readonly=False,
    )
    l10n_co_apidian_software_manufacturer = fields.Char(
        related='company_id.l10n_co_apidian_software_manufacturer',
        readonly=False,
    )
    l10n_co_apidian_software_business_name = fields.Char(
        related='company_id.l10n_co_apidian_software_business_name',
        readonly=False,
    )
    l10n_co_apidian_software_nit = fields.Char(related='company_id.l10n_co_apidian_software_nit', readonly=False)
    l10n_co_apidian_software_name = fields.Char(related='company_id.l10n_co_apidian_software_name', readonly=False)
