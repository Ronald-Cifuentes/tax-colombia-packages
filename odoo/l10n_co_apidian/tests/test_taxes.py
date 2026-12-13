from odoo.exceptions import ValidationError
from odoo.tests import tagged

from .common import ApidianCommon


@tagged('post_install', '-at_install')
class TestTaxes(ApidianCommon):

    def test_colombian_chart_taxes_carry_their_dian_scheme(self):
        chart = self.env['account.chart.template']
        taxes = ('l10n_co_tax_8', 'l10n_co_tax_53', 'l10n_co_tax_11')
        codes = [chart.ref(xmlid).l10n_co_apidian_code for xmlid in taxes]
        self.assertEqual(codes, ['01', '06', False])

    def test_dian_schemes_follow_the_tax_computation(self):
        self.assertEqual(self.fixed_tax(66.0, l10n_co_apidian_code='22').l10n_co_apidian_code, '22')
        with self.assertRaisesRegex(ValidationError, 'does not match'):
            self.fixed_tax(66.0, l10n_co_apidian_code='01')
        with self.assertRaisesRegex(ValidationError, 'does not match'):
            self.percent_tax(8.0, l10n_co_apidian_code='22')
