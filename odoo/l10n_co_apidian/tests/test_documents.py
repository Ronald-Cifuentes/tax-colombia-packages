from odoo import Command
from odoo.exceptions import UserError
from odoo.tests import tagged

from .common import CUFE, INVOICE_DATE, INVOICE_NAME, ApidianCommon

BASE = '100000.00'
DISCOUNTED_BASE = '90000.00'
EXPORT_BASE = '200000.00'
CUSTOMER = {
    'identification_number': '900765432',
    'dv': '6',
    'type_document_identification_id': 6,
    'type_organization_id': 1,
    'name': 'CLIENTE DEMO S.A.S.',
    'phone': '3104567890',
    'address': 'CRA 45 # 10-20 OF 301',
    'email': 'cliente@example.com',
    'merchant_registration': '0000001',
    'postal_zone_code': '110111',
    'municipality_name': 'Bogotá',
    'state_name': 'Bogotá',
    'country_id': 46,
    'municipality_id': 149,
}
IVA_ON_BASE = {'tax_id': 1, 'tax_amount': '19000.00', 'taxable_amount': BASE, 'percent': '19.0000'}
IVA_ON_DISCOUNTED = {'tax_id': 1, 'tax_amount': '17100.00', 'taxable_amount': DISCOUNTED_BASE, 'percent': '19.0000'}
RETENTION = {'tax_id': 6, 'tax_amount': '2250.00', 'taxable_amount': DISCOUNTED_BASE, 'percent': '2.5000'}
PRODUCT_LINE = {
    'unit_measure_id': 440,
    'invoiced_quantity': '2.000000',
    'line_extension_amount': BASE,
    'free_of_charge_indicator': False,
    'tax_totals': [IVA_ON_BASE],
    'description': 'Producto de prueba',
    'code': 'P-001',
    'type_item_identification_id': 4,
    'price_amount': '50000.00',
    'base_quantity': '1',
}
TOTALS_WITH_IVA = {
    'line_extension_amount': BASE,
    'tax_exclusive_amount': BASE,
    'tax_inclusive_amount': '119000.00',
    'payable_amount': '119000.00',
}
REFERENCE = {'number': INVOICE_NAME, 'uuid': CUFE, 'issue_date': INVOICE_DATE}
CASH = {'payment_form_id': 1, 'payment_method_id': 10, 'payment_due_date': INVOICE_DATE, 'duration_measure': '0'}


@tagged('post_install', '-at_install')
class TestDocuments(ApidianCommon):

    def test_invoice_maps_discounts_taxes_withholdings_and_credit_terms(self):
        self.company_data['default_journal_sale'].l10n_co_apidian_resolution = '18760000001'
        invoice = self.create_move(
            INVOICE_NAME,
            lines=[
                self.product_line(discount=10.0, tax_ids=[Command.set((self.iva + self.retention).ids)]),
                {
                    'name': 'Servicio excluido',
                    'quantity': 1,
                    'price_unit': 5000.0,
                    'tax_ids': [Command.set(self.excluded.ids)],
                },
            ],
            invoice_payment_term_id=self.env.ref('account.account_payment_term_30days').id,
            narration='<p>Gracias por su compra</p>',
        )
        payload = self.sent_payload(invoice)
        self.assertEqual(payload, {
            'type_document_id': 1,
            'number': 990000001,
            'prefix': 'SETP',
            'resolution_number': '18760000001',
            'date': INVOICE_DATE,
            'notes': 'Gracias por su compra',
            'customer': CUSTOMER,
            'payment_form': {
                'payment_form_id': 2,
                'payment_method_id': 10,
                'payment_due_date': '2026-12-31',
                'duration_measure': '30',
            },
            'invoice_lines': [
                {
                    **PRODUCT_LINE,
                    'line_extension_amount': DISCOUNTED_BASE,
                    'tax_totals': [IVA_ON_DISCOUNTED],
                    'allowance_charges': [{
                        'charge_indicator': False,
                        'allowance_charge_reason': 'Discount',
                        'amount': '10000.00',
                        'base_amount': BASE,
                    }],
                },
                {
                    'unit_measure_id': 440,
                    'invoiced_quantity': '1.000000',
                    'line_extension_amount': '5000.00',
                    'free_of_charge_indicator': False,
                    'tax_totals': [],
                    'description': 'Servicio excluido',
                    'code': str(invoice.invoice_line_ids[1].id),
                    'type_item_identification_id': 4,
                    'price_amount': '5000.00',
                    'base_quantity': '1',
                },
            ],
            'tax_totals': [IVA_ON_DISCOUNTED],
            'with_holding_tax_total': [RETENTION],
            'legal_monetary_totals': {
                'line_extension_amount': '95000.00',
                'tax_exclusive_amount': DISCOUNTED_BASE,
                'tax_inclusive_amount': '112100.00',
                'payable_amount': '112100.00',
            },
        })

    def test_cash_invoice_omits_absent_optional_values(self):
        invoice = self.create_move(INVOICE_NAME, l10n_co_apidian_payment_means='47')
        payload = self.sent_payload(invoice)
        self.assertEqual(payload, {
            'type_document_id': 1,
            'number': 990000001,
            'prefix': 'SETP',
            'date': INVOICE_DATE,
            'customer': CUSTOMER,
            'payment_form': {**CASH, 'payment_method_id': 47},
            'invoice_lines': [PRODUCT_LINE],
            'tax_totals': [IVA_ON_BASE],
            'legal_monetary_totals': TOTALS_WITH_IVA,
        })

    def test_credit_note_references_the_accepted_invoice(self):
        credit_note = self._reverse_invoice(self.accept(self.create_move(INVOICE_NAME)))
        credit_note.write({'name': 'NC1', 'l10n_co_apidian_credit_concept': '2'})
        credit_note.action_post()
        payload = self.sent_payload(credit_note)
        self.assertEqual(payload, {
            'type_document_id': 4,
            'number': 1,
            'prefix': 'NC',
            'date': credit_note.invoice_date.isoformat(),
            'customer': CUSTOMER,
            'payment_form': {**CASH, 'payment_due_date': credit_note.invoice_date.isoformat()},
            'credit_note_lines': [PRODUCT_LINE],
            'tax_totals': [IVA_ON_BASE],
            'legal_monetary_totals': TOTALS_WITH_IVA,
            'discrepancyresponsecode': 2,
            'billing_reference': REFERENCE,
        })

    def test_credit_note_of_an_unsent_invoice_has_no_reference(self):
        credit_note = self._reverse_invoice(self.create_move(INVOICE_NAME))
        credit_note.name = 'NC2'
        credit_note.action_post()
        payload = self.sent_payload(credit_note)
        self.assertEqual(payload['type_operation_id'], 8)
        self.assertNotIn('billing_reference', payload)

    def test_debit_note_uses_requested_totals(self):
        debit_note = self._create_debit_note(self.accept(self.create_move(INVOICE_NAME)))
        debit_note.name = 'ND1'
        debit_note.action_post()
        payload = self.sent_payload(debit_note)
        self.assertEqual(payload, {
            'type_document_id': 5,
            'number': 1,
            'prefix': 'ND',
            'date': debit_note.invoice_date.isoformat(),
            'customer': CUSTOMER,
            'payment_form': {**CASH, 'payment_due_date': debit_note.invoice_date.isoformat()},
            'debit_note_lines': [PRODUCT_LINE],
            'tax_totals': [IVA_ON_BASE],
            'requested_monetary_totals': TOTALS_WITH_IVA,
            'discrepancyresponsecode': 4,
            'billing_reference': REFERENCE,
        })

    def test_support_document_to_a_resident_natural_person(self):
        support_document = self.create_move(
            'SEDS984000001',
            move_type='in_invoice',
            journal_id=self.support_journal.id,
            partner_id=self.person.id,
            lines=[{
                'name': 'Servicio de aseo',
                'quantity': 1,
                'price_unit': 100000.0,
                'tax_ids': [Command.set(self.purchase_retention.ids)],
            }],
        )
        payload = self.sent_payload(support_document)
        self.assertEqual(payload, {
            'type_document_id': 11,
            'number': 984000001,
            'prefix': 'SEDS',
            'date': INVOICE_DATE,
            'seller': {
                'identification_number': '1020304050',
                'type_document_identification_id': 3,
                'type_organization_id': 2,
                'name': 'Ana Pérez',
            },
            'payment_form': CASH,
            'invoice_lines': [{
                'unit_measure_id': 440,
                'invoiced_quantity': '1.000000',
                'line_extension_amount': BASE,
                'free_of_charge_indicator': False,
                'tax_totals': [],
                'description': 'Servicio de aseo',
                'code': str(support_document.invoice_line_ids.id),
                'type_item_identification_id': 4,
                'price_amount': BASE,
                'base_quantity': '1',
                'type_generation_transmition_id': 1,
                'start_date': INVOICE_DATE,
            }],
            'with_holding_tax_total': [{
                'tax_id': 6,
                'tax_amount': '2500.00',
                'taxable_amount': BASE,
                'percent': '2.5000',
            }],
            'legal_monetary_totals': {
                'line_extension_amount': BASE,
                'tax_exclusive_amount': '0.00',
                'tax_inclusive_amount': BASE,
                'payable_amount': BASE,
            },
        })

    def test_support_documents_to_foreign_sellers_and_their_adjustments(self):
        seller = self.env['res.partner'].create({
            'name': 'John Smith',
            'country_id': self.env.ref('base.us').id,
            'additional_identifiers': {'PASSPORT': 'AB123456'},
        })
        support_document = self.accept(self.create_move(
            'SEDS984000002',
            move_type='in_invoice',
            journal_id=self.support_journal.id,
            partner_id=seller.id,
            lines=[{'name': 'Consultoría', 'quantity': 1, 'price_unit': 200000.0, 'tax_ids': [Command.clear()]}],
        ))
        adjustment = self._reverse_invoice(support_document)
        adjustment.name = 'NAS1'
        adjustment.action_post()
        payload = self.sent_payload(adjustment)
        self.assertEqual(payload['type_document_id'], 13)
        self.assertEqual(payload['type_operation_id'], 24)
        self.assertEqual(payload['billing_reference'], {**REFERENCE, 'number': 'SEDS984000002'})
        self.assertEqual(payload['discrepancyresponsecode'], 1)
        self.assertEqual(payload['seller'], {
            'identification_number': 'AB123456',
            'type_document_identification_id': 7,
            'type_organization_id': 2,
            'name': 'John Smith',
            'country_id': 65,
        })
        self.assertNotIn('type_generation_transmition_id', payload['credit_note_lines'][0])

    def test_documents_outside_the_dian_contract_are_refused(self):
        wrong_number = self.create_move('INV/2026/00001')
        negative_line = self.create_move('SETP990000002', lines=[
            self.product_line(),
            {'name': 'Descuento global', 'quantity': 1, 'price_unit': -1000.0, 'tax_ids': [Command.clear()]},
        ])
        for move in (wrong_number, negative_line):
            with self.subTest(move=move.name), self.assertRaises(UserError), self.fake_api('invoice', {}):
                move._l10n_co_apidian_send()

    def test_free_lines_report_their_commercial_reference(self):
        invoice = self.create_move(INVOICE_NAME, lines=[
            self.product_line(price_unit=0.0),
            self.product_line(discount=100.0),
        ])
        payload = self.sent_payload(invoice)
        free_line = {
            **PRODUCT_LINE,
            'line_extension_amount': '0.00',
            'free_of_charge_indicator': True,
            'reference_price_id': 1,
            'tax_totals': [{**IVA_ON_BASE, 'tax_amount': '0.00', 'taxable_amount': '0.00'}],
        }
        self.assertEqual(payload['invoice_lines'], [free_line, free_line])
        self.assertEqual(payload['legal_monetary_totals'], {
            'line_extension_amount': '0.00',
            'tax_exclusive_amount': '0.00',
            'tax_inclusive_amount': '0.00',
            'payable_amount': '0.00',
        })

    def test_per_unit_taxes_report_units_instead_of_percentages(self):
        bag_tax = self.fixed_tax(66.0, name='INC Bolsas', l10n_co_apidian_code='22')
        invoice = self.create_move(INVOICE_NAME, lines=[{
            'product_id': self.product.id,
            'name': 'Bolsa plástica',
            'quantity': 2,
            'price_unit': 100.0,
            'tax_ids': [Command.set(bag_tax.ids)],
        }])
        payload = self.sent_payload(invoice)
        bag = {
            'tax_id': 10,
            'tax_amount': '132.00',
            'taxable_amount': '0.00',
            'unit_measure_id': 440,
            'per_unit_amount': '66.00',
            'base_unit_measure': '2.000000',
        }
        self.assertEqual(payload['invoice_lines'][0]['tax_totals'], [bag])
        self.assertEqual(payload['tax_totals'], [bag])
        self.assertEqual(payload['legal_monetary_totals']['tax_inclusive_amount'], '332.00')

    def test_foreign_currency_invoices_declare_the_exchange_rate(self):
        invoice = self.create_move(INVOICE_NAME, currency_id=self.dollar.id, lines=[
            self.product_line(price_unit=25.0),
        ])
        payload = self.sent_payload(invoice)
        self.assertEqual(
            [payload['idcurrency'], payload['calculationrate'], payload['calculationratedate']],
            [149, '4000.00', INVOICE_DATE],
        )
        self.assertEqual(payload['legal_monetary_totals']['payable_amount'], '59.50')

    def test_export_invoices_are_issued_in_pesos_with_the_supplement(self):
        export_journal = self.company_data['default_journal_sale'].copy({
            'name': 'Exportaciones',
            'code': 'SETE',
            'l10n_co_apidian_document': 'export',
        })
        exempt = self.env['account.chart.template'].ref('l10n_co_tax_10')
        invoice = self.create_move(
            'SETE1',
            journal_id=export_journal.id,
            partner_id=self.foreign_customer.id,
            currency_id=self.dollar.id,
            invoice_incoterm_id=self.env.ref('account.incoterm_FOB').id,
            incoterm_location='Cartagena',
            lines=[self.product_line(price_unit=25.0, tax_ids=[Command.set(exempt.ids)])],
        )
        payload = self.sent_payload(invoice)
        self.assertEqual(payload['type_document_id'], 2)
        self.assertNotIn('idcurrency', payload)
        self.assertEqual(payload['legal_monetary_totals']['payable_amount'], EXPORT_BASE)
        self.assertEqual(payload['deliveryterms'], {
            'special_terms': 'Cartagena',
            'loss_risk_responsibility_code': 'FOB',
            'loss_risk': self.env.ref('account.incoterm_FOB').name,
        })
        self.assertEqual(payload['k_supplement'], {
            'conveyance': '',
            'transport_document_type': '',
            'transport_document_number': '',
            'transporter_processor': '',
            'insurance_carrier': '',
            'responsible_incharge': invoice.invoice_user_id.name,
            'departure_place': '',
            'merchandise_origin_country': 'Colombia',
            'destination': 'United States',
            'payment_means': '',
            'observations': '',
            'FctConvCop': '4000.00',
            'MonedaCop': 'COP',
            'SubTotalCop': EXPORT_BASE,
            'DescuentoDetalleCop': '0.00',
            'RecargoDetalleCop': '0.00',
            'TotalBrutoFacturaCop': EXPORT_BASE,
            'TotIvaCop': '0.00',
            'TotIncCop': '0.00',
            'TotBolCop': '0.00',
            'ImpOtroCop': '0.00',
            'MntImpCop': '0.00',
            'TotalNetoFacturaCop': EXPORT_BASE,
            'MntDctoCop': '0.00',
            'MntRcgoCop': '0.00',
            'VlrPagarCop': EXPORT_BASE,
            'ReteFueCop': '0.00',
            'ReteIvaCop': '0.00',
            'ReteIcaCop': '0.00',
            'TotAnticiposCop': '0.00',
        })

    def test_fiscal_responsibilities_regime_and_tax_scheme(self):
        self.customer.write({
            'l10n_co_apidian_responsibility_ids': [Command.set([
                self.env.ref('l10n_co_apidian.responsibility_o_13').id,
                self.env.ref('l10n_co_apidian.responsibility_o_15').id,
            ])],
            'l10n_co_apidian_regime': '48',
            'l10n_co_apidian_tax_scheme': '01',
        })
        payload = self.sent_payload(self.create_move(INVOICE_NAME))
        self.assertEqual(payload['customer'], {
            **CUSTOMER,
            'type_liability_ids': [7, 9],
            'type_regime_id': 1,
            'tax_id': 1,
        })

    def test_roles_follow_the_document_and_the_configuration(self):
        invoice = self.create_move(INVOICE_NAME)
        bill = self.create_move('FV-SUPPLIER-1', move_type='in_invoice')
        entry = self.env['account.move'].create({'move_type': 'entry', 'line_ids': []})
        self.assertEqual(
            [invoice.l10n_co_apidian_role, bill.l10n_co_apidian_role, entry.l10n_co_apidian_role],
            ['issue', 'receive', False],
        )
        self.company.sudo().l10n_co_apidian_url = False
        self.assertFalse(invoice.l10n_co_apidian_role)
