from odoo.tests import BaseCase, tagged

from odoo.addons.l10n_co_apidian.tests.common import manifest


@tagged('post_install', '-at_install')
class TestManifest(BaseCase):

    def test_the_bridge_installs_itself_with_the_point_of_sale(self):
        values = manifest('l10n_co_apidian_pos')
        self.assertEqual(
            [values['license'], values['depends'], values['auto_install']],
            ['Other OSI approved licence', ['l10n_co_apidian', 'point_of_sale'], True],
        )
