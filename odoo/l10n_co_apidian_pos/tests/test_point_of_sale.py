import json
from datetime import timedelta

from odoo import Command
from odoo.tests import tagged

from odoo.addons.account.tests.common import AccountTestInvoicingCommon
from odoo.addons.l10n_co_apidian.tests.common import BEARER, CUFE, URL, accepted_document, fake_api
from odoo.addons.point_of_sale.tests.common import TestPoSCommon

COLOMBIAN_OFFSET = timedelta(hours=-5)
TICKET_TOTAL = 2380.0
REFUND_TOTAL = -1190.0
SUBTOTAL = '2000.00'
IVA = {'tax_id': 1, 'tax_amount': '380.00', 'taxable_amount': SUBTOTAL, 'percent': '19.0000'}
SOFTWARE_MANUFACTURER = {
    'name': 'Ana Gómez',
    'business_name': 'Software POS S.A.S.',
    'identification_number': '901234567',
    'software_name': 'Caja Odoo',
}
FINAL_CONSUMER = {
    'identification_number': '222222222222',
    'type_document_identification_id': 3,
    'type_organization_id': 2,
    'name': 'Consumidor final',
}


@tagged('post_install', '-at_install')
class TestPointOfSale(TestPoSCommon):

    @classmethod
    @AccountTestInvoicingCommon.setup_country('co')
    def setUpClass(cls):
        super().setUpClass()
        cls.company.sudo().write({
            'l10n_co_apidian_url': URL,
            'l10n_co_apidian_token': BEARER,
            'l10n_co_apidian_software_manufacturer': SOFTWARE_MANUFACTURER['name'],
            'l10n_co_apidian_software_business_name': SOFTWARE_MANUFACTURER['business_name'],
            'l10n_co_apidian_software_nit': SOFTWARE_MANUFACTURER['identification_number'],
            'l10n_co_apidian_software_name': SOFTWARE_MANUFACTURER['software_name'],
        })
        sequences = cls.env['ir.sequence']
        cls.basic_config.write({
            'l10n_co_apidian_sequence_id': sequences.create({
                'name': 'POS', 'prefix': 'POS', 'number_next': 1001, 'implementation': 'no_gap',
            }).id,
            'l10n_co_apidian_refund_sequence_id': sequences.create({
                'name': 'NAP', 'prefix': 'NAP', 'implementation': 'no_gap',
            }).id,
            'payment_method_ids': [Command.link(cls.pay_later_pm.id)],
        })
        cls.buyer = cls.env['res.partner'].create({
            'name': 'CLIENTE POS S.A.S.',
            'is_company': True,
            'country_id': cls.env.ref('base.co').id,
            'vat': '900765432-6',
        })
        iva = cls.env['account.chart.template'].ref('l10n_co_tax_8')
        cls.coffee = cls.create_product('Café', cls.categ_basic, 1000.0, tax_ids=iva.ids)

    def setUp(self):
        super().setUp()
        self.env.transaction.invalidate_ormcache()
        self.config = self.basic_config
        self.open_new_session()

    def sync(self, order_data, path, response):
        orders = self.env['pos.order']
        with fake_api(path, response) as api:
            orders.sync_from_ui([order_data])
        return orders.search([('uuid', '=', order_data['uuid'])]), [json.loads(call.body) for call in api.calls]

    def ticket(self, response=None):
        return self.sync(
            self.create_ui_order_data([(self.coffee, 2)], payments=[(self.bank_pm1, TICKET_TOTAL)]),
            'eqdoc',
            response or accepted_document(),
        )

    def refund(self, order):
        return self.sync(
            self.create_ui_order_data(
                [{'product': self.coffee, 'quantity': -1, 'refunded_orderline_id': order.lines.id}],
                payments=[(self.cash_pm1, REFUND_TOTAL)],
            ),
            'credit-note',
            accepted_document(),
        )

    def test_paid_orders_become_electronic_pos_documents(self):
        order, payloads = self.ticket()
        moment = order._l10n_co_apidian_moment()
        date = moment.date().isoformat()
        self.assertEqual(moment.utcoffset(), COLOMBIAN_OFFSET)
        self.assertEqual(payloads, [{
            'type_document_id': 15,
            'number': 1001,
            'prefix': 'POS',
            'date': date,
            'time': moment.strftime('%H:%M:%S'),
            'customer': FINAL_CONSUMER,
            'payment_form': [{
                'payment_form_id': 1,
                'payment_method_id': 48,
                'payment_due_date': date,
                'duration_measure': '0',
            }],
            'invoice_lines': [{
                'unit_measure_id': 440,
                'invoiced_quantity': '2.000000',
                'line_extension_amount': SUBTOTAL,
                'free_of_charge_indicator': False,
                'tax_totals': [IVA],
                'description': 'Café',
                'code': str(self.coffee.id),
                'type_item_identification_id': 4,
                'base_quantity': '1',
                'price_amount': '1000.00',
            }],
            'tax_totals': [IVA],
            'legal_monetary_totals': {
                'line_extension_amount': SUBTOTAL,
                'tax_exclusive_amount': SUBTOTAL,
                'tax_inclusive_amount': '2380.00',
                'payable_amount': '2380.00',
            },
            'cash_information': {
                'plate_number': self.config.name,
                'location': '',
                'cashier': order.user_id.name,
                'cash_type': 'POS',
                'sales_code': order.pos_reference or order.name,
                'subtotal': SUBTOTAL,
            },
            'software_manufacturer': SOFTWARE_MANUFACTURER,
            'buyer_benefits': {'code': '222222222222', 'name': 'Consumidor final', 'points': '0'},
        }])
        self.assertRecordValues(order, [{
            'l10n_co_apidian_state': 'accepted',
            'l10n_co_apidian_cufe': CUFE,
            'l10n_co_apidian_prefix': 'POS',
            'l10n_co_apidian_number': 1001,
            'l10n_co_apidian_sendable': False,
        }])
        receipt = order.order_receipt_generate_data()['extra_data']['l10n_co_apidian']
        self.assertEqual([receipt['number'], receipt['cude']], ['POS1001', CUFE])
        self.assertTrue(receipt['qr'].startswith('data:image/png;base64,'))

    def test_tickets_are_not_sent_without_the_software_manufacturer(self):
        self.company.sudo().l10n_co_apidian_software_nit = False
        order, payloads = self.ticket()
        self.assertEqual(payloads, [])
        self.assertFalse(order.l10n_co_apidian_number)
        self.assertIn('Set the POS software manufacturer', order.message_ids[0].body)

    def test_refunds_become_adjustment_notes_of_the_ticket(self):
        order = self.ticket()[0]
        refund, payloads = self.refund(order)
        payload = payloads[0]
        self.assertEqual(
            [payload['type_document_id'], payload['is_eqdoc'], payload['discrepancyresponsecode'], payload['prefix']],
            [26, True, 1, 'NAP'],
        )
        self.assertEqual(payload['billing_reference'], {
            'number': 'POS1001',
            'uuid': CUFE,
            'issue_date': order._l10n_co_apidian_date().isoformat(),
            'type_document_id': 15,
        })
        self.assertEqual(payload['credit_note_lines'][0]['invoiced_quantity'], '1.000000')
        self.assertEqual(payload['legal_monetary_totals']['payable_amount'], '1190.00')
        self.assertEqual(payload['payment_form'][0]['payment_method_id'], 10)
        self.assertNotIn('cash_information', payload)
        self.assertEqual(refund.l10n_co_apidian_state, 'accepted')

    def test_failures_are_logged_without_blocking_the_sale_and_keep_the_number(self):
        failure = {'success': False, 'message': 'El servicio de la DIAN no está disponible'}
        order = self.ticket(failure)[0]
        self.assertFalse(order.l10n_co_apidian_state)
        self.assertTrue(order.l10n_co_apidian_sendable)
        self.assertIn('El servicio de la DIAN no está disponible', order.message_ids[0].body)
        refund = self.refund(order)[0]
        self.assertFalse(refund.l10n_co_apidian_number)
        self.assertIn('has no CUDE', refund.message_ids[0].body)
        with fake_api('eqdoc', accepted_document()) as api:
            order.action_l10n_co_apidian_send()
        self.assertEqual(json.loads(api.calls[0].body)['number'], 1001)
        self.assertEqual(order.l10n_co_apidian_state, 'accepted')

    def test_payment_methods_and_customers_map_to_dian_data(self):
        self.assertEqual(
            [method.l10n_co_apidian_payment_means for method in (self.cash_pm1, self.bank_pm1, self.pay_later_pm)],
            ['10', '48', '1'],
        )
        order_data = self.create_ui_order_data(
            [(self.coffee, 2)], customer=self.buyer, payments=[(self.pay_later_pm, TICKET_TOTAL)],
        )
        payload = self.sync(order_data, 'eqdoc', accepted_document())[1][0]
        self.assertEqual(payload['payment_form'][0]['payment_form_id'], 2)
        self.assertEqual(payload['buyer_benefits'], {'code': '900765432', 'name': 'CLIENTE POS S.A.S.', 'points': '0'})

    def test_invoiced_orders_carry_the_means_of_their_main_payment(self):
        order_data = self.create_ui_order_data(
            [(self.coffee, 2)],
            customer=self.buyer,
            is_invoiced=True,
            payments=[(self.cash_pm1, 1000.0), (self.bank_pm1, TICKET_TOTAL - 1000.0)],
        )
        order, payloads = self.sync(order_data, 'eqdoc', accepted_document())
        self.assertEqual(payloads, [])
        self.assertEqual(order.account_move.l10n_co_apidian_payment_means, '48')
