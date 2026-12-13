import requests

from odoo.exceptions import UserError
from odoo.tests import tagged
from odoo.tests.common import MockHTTPClient

from .common import BEARER, URL, ApidianCommon


def refuse_connection(request):
    raise requests.ConnectionError(request.url)


@tagged('post_install', '-at_install')
class TestApi(ApidianCommon):

    def test_requests_carry_the_bearer_token_and_ask_for_json(self):
        with self.fake_api('status/document/1', {'message': 'ok'}) as api:
            self.assertEqual(self.company._l10n_co_apidian_request('POST', 'status/document/1'), {'message': 'ok'})
        self.assertEqual(api.calls[0].headers['Authorization'], f'Bearer {BEARER}')
        self.assertEqual(api.calls[0].headers['Accept'], 'application/json')

    def test_text_responses_become_messages(self):
        with MockHTTPClient(url=f'{URL}/send-email', return_body='Envio realizado'):
            response = self.company._l10n_co_apidian_request('POST', 'send-email')
        self.assertEqual(response, {'message': 'Envio realizado'})

    def test_failures_surface_the_api_message(self):
        cases = [
            (500, {'success': False, 'message': 'Error interno del servidor', 'error': 'Unauthenticated.'},
             'Error interno del servidor\nUnauthenticated.'),
            (200, {'success': False, 'message': 'El servicio de la DIAN no está disponible'},
             'El servicio de la DIAN no está disponible'),
        ]
        for status, content, message in cases:
            with (
                self.subTest(status=status),
                MockHTTPClient(url=f'{URL}/invoice', return_status=status, return_json=content),
                self.assertRaisesRegex(UserError, f'^{message}$'),
            ):
                self.company._l10n_co_apidian_request('POST', 'invoice', {})

    def test_unreachable_api(self):
        with (
            MockHTTPClient(url=f'{URL}/invoice', side_effect=refuse_connection),
            self.assertRaisesRegex(UserError, 'could not be reached'),
        ):
            self.company._l10n_co_apidian_request('POST', 'invoice', {})

    def test_catalog_codes_resolve_to_the_lowest_api_id(self):
        with self.fake_api('invoice', {}):
            self.assertEqual(self.company._l10n_co_apidian_id('UnitMeasure', 'ONZ'), 907)
            with self.assertRaisesRegex(UserError, 'UnitMeasure has no code KMT'):
                self.company._l10n_co_apidian_id('UnitMeasure', 'KMT')

    def test_natural_person_without_address(self):
        with self.fake_api('invoice', {}):
            self.assertEqual(self.person._l10n_co_apidian_party(self.company), {
                'identification_number': '1020304050',
                'type_document_identification_id': 3,
                'type_organization_id': 2,
                'name': 'Ana Pérez',
            })

    def test_partner_without_identification_is_refused(self):
        partner = self.env['res.partner'].create({'name': 'Sin documento'})
        with self.assertRaisesRegex(UserError, 'Sin documento'):
            partner._l10n_co_apidian_party(self.company)

    def test_company_identification_drops_the_check_digit(self):
        self.assertEqual(self.company.partner_id._l10n_co_apidian_identification(), ('900123456', '8'))
