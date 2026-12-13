from odoo import models

from odoo.addons.account.models.chart_template import template


class AccountChartTemplate(models.AbstractModel):
    _inherit = 'account.chart.template'

    @template('co', 'account.tax')
    def _get_co_apidian_account_tax(self):
        return self._parse_csv('co', 'account.tax', module='l10n_co_apidian')
