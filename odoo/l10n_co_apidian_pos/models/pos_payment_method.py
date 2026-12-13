from odoo import api, fields, models

from odoo.addons.l10n_co_apidian.models.account_move import PAYMENT_MEANS

MEANS_BY_TYPE = {'cash': '10', 'bank': '48', 'pay_later': '1'}


class PosPaymentMethod(models.Model):
    _inherit = 'pos.payment.method'

    l10n_co_apidian_payment_means = fields.Selection(
        PAYMENT_MEANS,
        string="DIAN Payment Means",
        compute='_compute_l10n_co_apidian_payment_means',
        store=True,
        readonly=False,
    )

    @api.depends('type')
    def _compute_l10n_co_apidian_payment_means(self):
        for method in self:
            method.l10n_co_apidian_payment_means = MEANS_BY_TYPE[method.type]
