from odoo.exceptions import UserError
from odoo.tests import tagged
from odoo.tests.common import MockHTTPClient

from .common import INVOICE_NAME, URL, ApidianCommon, accepted_document, dian_response

EDI = 'l10n_co_apidian'
MOVE_SEND = 'account.move.send'


@tagged('post_install', '-at_install')
class TestSend(ApidianCommon):

    def send(self, invoice, extra_edis, **settings):
        self.env[MOVE_SEND]._generate_and_send_invoices(
            invoice, sending_methods=['manual'], extra_edis=extra_edis, **settings,
        )

    def test_pending_documents_are_offered_to_the_dian(self):
        invoice = self.create_move(INVOICE_NAME)
        move_send = self.env[MOVE_SEND]
        self.assertIn(EDI, move_send._get_default_extra_edis(invoice))
        self.accept(invoice)
        self.assertNotIn(EDI, move_send._get_default_extra_edis(invoice))

    def test_point_of_sale_path_sends_and_attaches_the_attached_document(self):
        invoice = self.create_move(INVOICE_NAME)
        with self.fake_api('invoice', accepted_document()):
            invoice._generate_and_send()
        self.assertEqual(invoice.l10n_co_apidian_state, 'accepted')
        attachments = self.env[MOVE_SEND]._get_invoice_extra_attachments(invoice)
        self.assertIn(invoice.l10n_co_apidian_attachment_id, attachments)

    def test_rejected_documents_stop_the_sending(self):
        invoice = self.create_move(INVOICE_NAME)
        rejection = dian_response(False, errors=['Regla: FAD06, Rechazo: Numero fuera de rango'])
        with self.fake_api('invoice', rejection), self.assertRaisesRegex(UserError, 'FAD06'):
            self.send(invoice, [EDI])

    def test_unreachable_api_is_reported_on_the_document(self):
        invoice = self.create_move(INVOICE_NAME)
        with MockHTTPClient(url=f'{URL}/listing', return_status=503, return_json={'message': 'Service Unavailable'}):
            self.send(invoice, [EDI], allow_raising=False)
        self.assertFalse(invoice.l10n_co_apidian_state)
        self.assertIn('Service Unavailable', invoice.message_ids[0].body)

    def test_documents_are_not_sent_without_the_dian_option(self):
        invoice = self.create_move(INVOICE_NAME)
        self.send(invoice, [])
        self.assertFalse(invoice.l10n_co_apidian_state)
