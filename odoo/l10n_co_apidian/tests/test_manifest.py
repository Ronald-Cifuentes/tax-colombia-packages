from odoo.tests import BaseCase, tagged

from .common import manifest


@tagged('post_install', '-at_install')
class TestManifest(BaseCase):

    def test_the_module_is_free_software_depending_only_on_community(self):
        values = manifest('l10n_co_apidian')
        self.assertEqual([values['license'], values['depends']], ['Other OSI approved licence', ['base_address_extended', 'l10n_co']])
