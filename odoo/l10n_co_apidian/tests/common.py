import json
from contextlib import contextmanager

from odoo import Command
from odoo.tests.common import MockHTTPClient
from odoo.tools.misc import file_path

from odoo.addons.account.tests.common import AccountTestInvoicingCommon

URL = 'https://apidian.test/api/ubl2.1'
BEARER = 'odoo-test-bearer'
INVOICE_DATE = '2026-12-01'
CUFE = 'ab' * 48
QR = f'https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey={CUFE}'
ATTACHED_DOCUMENT = 'PEF0dGFjaGVkRG9jdW1lbnQvPg=='
PDF_CONTENT = 'JVBERi0xLjQ='
INVOICE_NAME = 'SETP990000001'
PDF_NAME = 'FES-SETP990000001.pdf'
ATTACHED_NAME = 'ad09001234560002600000001.xml'
ACCEPTED_STATUS = 'Procesado Correctamente.'
REJECTED_STATUS = 'Documento con errores en campos mandatorios.'
LISTING = {
    'Country': [{'id': 46, 'code': 'CO'}, {'id': 65, 'code': 'US'}],
    'Event': [{'id': 1, 'code': '030'}, {'id': 2, 'code': '031'}, {'id': 3, 'code': '032'}, {'id': 4, 'code': '033'}],
    'Municipality': [{'id': 149, 'code': '11001'}],
    'PaymentForm': [{'id': 1, 'code': '1'}, {'id': 2, 'code': '2'}],
    'PaymentMethod': [
        {'id': 10, 'code': '10'}, {'id': 47, 'code': '47'}, {'id': 48, 'code': '48'}, {'id': 1, 'code': '1'},
    ],
    'ReferencePrice': [{'id': 1, 'code': '01'}],
    'Tax': [
        {'id': 1, 'code': '01'}, {'id': 4, 'code': '04'}, {'id': 5, 'code': '05'}, {'id': 6, 'code': '06'},
        {'id': 10, 'code': '22'},
    ],
    'TypeCurrency': [{'id': 35, 'code': 'COP'}, {'id': 149, 'code': 'USD'}],
    'TypeDocumentIdentification': [{'id': 3, 'code': '13'}, {'id': 6, 'code': '31'}, {'id': 7, 'code': '41'}],
    'TypeGenerationTransmition': [{'id': 1, 'code': '1'}],
    'TypeItemIdentification': [{'id': 4, 'code': '999'}],
    'TypeLiability': [{'id': 7, 'code': 'O-13'}, {'id': 9, 'code': 'O-15'}],
    'TypeOrganization': [{'id': 1, 'code': '1'}, {'id': 2, 'code': '2'}],
    'TypeRegime': [{'id': 1, 'code': '48'}, {'id': 2, 'code': '49'}],
    'TypeRejection': [{'id': 1, 'code': '01'}, {'id': 3, 'code': '03'}],
    'UnitMeasure': [{'id': 440, 'code': 'C62'}, {'id': 910, 'code': 'ONZ'}, {'id': 907, 'code': 'ONZ'}],
}


def dian_response(valid, operation='SendBillSync', errors=None, **extra):
    return {
        'success': True,
        'message': 'Documento procesado',
        'ResponseDian': {'Envelope': {'Body': {f'{operation}Response': {f'{operation}Result': {
            'IsValid': 'true' if valid else 'false',
            'StatusDescription': ACCEPTED_STATUS if valid else REJECTED_STATUS,
            'StatusMessage': {'_attributes': {'nil': 'true'}},
            'ErrorMessage': {'string': errors} if errors else {'_attributes': {'nil': 'true'}},
            'XmlDocumentKey': CUFE,
        }}}}},
        **extra,
    }


def manifest(module):
    path = file_path(f'{module}/__manifest__.py')
    with open(path, encoding='utf-8') as source:
        return eval(compile(source.read(), path, 'eval'), {'__builtins__': {}})


@contextmanager
def fake_api(path, response, *, method='POST', status=200):
    with (
        MockHTTPClient(url=f'{URL}/listing', method='GET', return_json=LISTING),
        MockHTTPClient(url=f'{URL}/{path}', method=method, return_json=response, return_status=status) as api,
    ):
        yield api


def accepted_document(**extra):
    return dian_response(
        True,
        QRStr=QR,
        urlinvoicepdf=PDF_NAME,
        urlinvoiceattached=ATTACHED_NAME,
        attacheddocument=ATTACHED_DOCUMENT,
        **extra,
    )


class ApidianCommon(AccountTestInvoicingCommon):

    @classmethod
    @AccountTestInvoicingCommon.setup_country('co')
    def setUpClass(cls):
        super().setUpClass()
        cls.company = cls.company_data['company']
        cls.company.sudo().write({'l10n_co_apidian_url': URL, 'l10n_co_apidian_token': BEARER})
        cls.company.partner_id.vat = '900123456-8'
        cls.colombia = cls.env.ref('base.co')
        partners = cls.env['res.partner']
        cls.customer = partners.create({
            'name': 'CLIENTE DEMO S.A.S.',
            'is_company': True,
            'country_id': cls.colombia.id,
            'vat': '900765432-6',
            'street': 'CRA 45 # 10-20',
            'street2': 'OF 301',
            'city_id': cls.env.ref('l10n_co_apidian.city_co_11001').id,
            'city': 'Bogotá',
            'state_id': cls.env.ref('base.state_co_03').id,
            'zip': '110111',
            'phone': '3104567890',
            'email': 'cliente@example.com',
            'additional_identifiers': {'OTHER': '0000001'},
        })
        cls.person = partners.create({
            'name': 'Ana Pérez',
            'additional_identifiers': {'CO_CC': '1020304050'},
        })
        chart = cls.env['account.chart.template']
        cls.iva = chart.ref('l10n_co_tax_8')
        cls.retention = chart.ref('l10n_co_tax_53')
        cls.excluded = chart.ref('l10n_co_tax_11')
        cls.purchase_iva = chart.ref('l10n_co_tax_1')
        cls.purchase_retention = chart.ref('l10n_co_tax_19')
        cls.product = cls._create_product(name='Producto', default_code='P-001', lst_price=50000.0, taxes_id=cls.iva)
        cls.foreign_customer = partners.create({
            'name': 'FOREIGN BUYER INC',
            'is_company': True,
            'country_id': cls.env.ref('base.us').id,
            'additional_identifiers': {'PASSPORT': 'X4567891'},
            'city': 'Miami',
        })
        cls.dollar = cls.setup_other_currency('USD', rates=[('2026-01-01', 0.00025)])
        cls.support_journal = cls.env['account.journal'].create({
            'name': 'Documento soporte',
            'code': 'SEDS',
            'type': 'purchase',
            'l10n_co_apidian_document': 'support',
        })

    def setUp(self):
        super().setUp()
        self.env.transaction.invalidate_ormcache()

    fake_api = staticmethod(fake_api)

    def create_move(self, name, move_type='out_invoice', lines=None, **values):
        move = self.env['account.move'].create({
            'move_type': move_type,
            'partner_id': self.customer.id,
            'invoice_date': INVOICE_DATE,
            'invoice_line_ids': [Command.create(line) for line in lines or [self.product_line()]],
            **values,
        })
        move.name = name
        move.action_post()
        return move

    def product_line(self, **values):
        return {
            'product_id': self.product.id,
            'name': 'Producto de prueba',
            'quantity': 2,
            'price_unit': 50000.0,
            **values,
        }

    def sent_payload(self, move):
        with self.fake_api(move._l10n_co_apidian_document().path, accepted_document()) as api:
            move._l10n_co_apidian_send()
        return json.loads(api.calls[0].body)

    def accept(self, move):
        self.sent_payload(move)
        return move
