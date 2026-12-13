import json

from odoo.exceptions import UserError
from odoo.tests import tagged

from .common import (
    ATTACHED_DOCUMENT,
    ATTACHED_NAME,
    CUFE,
    INVOICE_NAME,
    PDF_CONTENT,
    PDF_NAME,
    QR,
    ApidianCommon,
    accepted_document,
    dian_response,
)

EVENTS = 'send-event-data'


@tagged('post_install', '-at_install')
class TestResponses(ApidianCommon):

    def test_accepted_documents_keep_the_dian_evidence_and_lock_the_move(self):
        invoice = self.create_move(INVOICE_NAME)
        with self.fake_api('invoice', accepted_document()):
            invoice.action_l10n_co_apidian_send()
        self.assertRecordValues(invoice, [{
            'l10n_co_apidian_state': 'accepted',
            'l10n_co_apidian_cufe': CUFE,
            'l10n_co_apidian_qr': QR,
            'l10n_co_apidian_pdf_name': PDF_NAME,
        }])
        self.assertRecordValues(invoice.l10n_co_apidian_attachment_id, [{
            'name': ATTACHED_NAME,
            'raw': b'<AttachedDocument/>',
            'res_id': invoice.id,
        }])
        self.assertIn('Procesado Correctamente.', invoice.message_ids[0].body)
        with self.assertRaisesRegex(UserError, 'request a cancellation'):
            invoice.button_draft()

    def test_rejections_record_every_dian_message(self):
        invoice = self.create_move(INVOICE_NAME)
        with self.fake_api('invoice', dian_response(False, errors='Regla: FAJ43b, Rechazo: Nombre no corresponde')):
            messages = invoice._l10n_co_apidian_send()
        self.assertEqual(messages, [
            'Documento con errores en campos mandatorios.',
            'Regla: FAJ43b, Rechazo: Nombre no corresponde',
        ])
        self.assertRecordValues(invoice, [{'l10n_co_apidian_state': 'rejected', 'l10n_co_apidian_cufe': CUFE}])
        self.assertFalse(invoice.l10n_co_apidian_attachment_id)
        self.assertFalse(invoice._is_draft_disabled())

    def test_status_queries_update_the_state_without_duplicating_evidence(self):
        invoice = self.accept(self.create_move(INVOICE_NAME))
        attachment = invoice.l10n_co_apidian_attachment_id
        status = dian_response(
            True, 'GetStatus', errors=['Regla: FAK24, Notificación: email'], attacheddocument=ATTACHED_DOCUMENT,
        )
        status['ResponseDian']['Envelope']['Body']['GetStatusResponse']['GetStatusResult']['XmlDocumentKey'] = {}
        with self.fake_api(f'status/document/{CUFE}', status):
            invoice.action_l10n_co_apidian_status()
        self.assertRecordValues(invoice, [{
            'l10n_co_apidian_state': 'accepted',
            'l10n_co_apidian_cufe': CUFE,
            'l10n_co_apidian_qr': QR,
            'l10n_co_apidian_pdf_name': PDF_NAME,
            'l10n_co_apidian_attachment_id': attachment.id,
        }])
        self.assertIn('Regla: FAK24, Notificación: email', invoice.message_ids[0].body)

    def test_status_of_a_lost_response_attaches_the_document(self):
        invoice = self.create_move(INVOICE_NAME, l10n_co_apidian_cufe=CUFE)
        status = dian_response(True, 'GetStatus', attacheddocument=ATTACHED_DOCUMENT)
        with self.fake_api(f'status/document/{CUFE}', status):
            invoice.action_l10n_co_apidian_status()
        self.assertEqual(invoice.l10n_co_apidian_attachment_id.name, f'{INVOICE_NAME}.xml')

    def test_unexpected_responses_are_refused(self):
        invoice = self.create_move(INVOICE_NAME, l10n_co_apidian_cufe=CUFE)
        with (
            self.fake_api(f'status/document/{CUFE}', {'message': 'Undefined property'}),
            self.assertRaisesRegex(UserError, 'Unexpected DIAN API response: Undefined property'),
        ):
            invoice.action_l10n_co_apidian_status()

    def test_pdf_download_attaches_the_graphic_representation(self):
        invoice = self.accept(self.create_move(INVOICE_NAME))
        download = f'download/900123456/{PDF_NAME}/BASE64'
        with self.fake_api(download, {'success': True, 'filebase64': PDF_CONTENT}, method='GET'):
            invoice.action_l10n_co_apidian_pdf()
        self.assertRecordValues(invoice.message_ids[0].attachment_ids, [{
            'name': PDF_NAME,
            'raw': b'%PDF-1.4',
            'mimetype': 'application/pdf',
        }])

    def test_email_through_the_api(self):
        invoice = self.accept(self.create_move(INVOICE_NAME))
        with self.fake_api('send-email', {'success': True, 'message': 'Envio realizado con éxito'}) as api:
            invoice.action_l10n_co_apidian_email()
        self.assertEqual(json.loads(api.calls[0].body), {'prefix': 'SETP', 'number': '990000001'})
        self.assertIn('Envio realizado con éxito', invoice.message_ids[0].body)

    def test_radian_events_on_received_invoices(self):
        bill = self.create_move('FV-SUPPLIER-1', move_type='in_invoice', l10n_co_apidian_cufe=CUFE)
        with self.fake_api(EVENTS, dian_response(True, 'SendEventUpdateStatus')) as api:
            bill.with_context(l10n_co_apidian_event='030').action_l10n_co_apidian_event()
        self.assertEqual(json.loads(api.calls[0].body), {'event_id': 1, 'document_reference': {'cufe': CUFE}})
        self.assertEqual(bill.l10n_co_apidian_event, '030')
        bill.l10n_co_apidian_claim_reason = '03'
        with self.fake_api(EVENTS, dian_response(True, 'SendEventUpdateStatus')) as api:
            bill.with_context(l10n_co_apidian_event='031').action_l10n_co_apidian_event()
        self.assertEqual(json.loads(api.calls[0].body)['type_rejection_id'], 3)
        self.assertEqual(bill.l10n_co_apidian_event, '031')

    def test_rejected_events_change_nothing(self):
        bill = self.create_move('FV-SUPPLIER-2', move_type='in_invoice', l10n_co_apidian_cufe=CUFE)
        rejection = dian_response(
            False, 'SendEventUpdateStatus', errors=['Regla: 90, Rechazo: Documento procesado anteriormente'],
        )
        with self.fake_api(EVENTS, rejection), self.assertRaisesRegex(UserError, 'Regla: 90'):
            bill.with_context(l10n_co_apidian_event='032').action_l10n_co_apidian_event()
        self.assertFalse(bill.l10n_co_apidian_event)

    def test_the_invoice_report_shows_cufe_and_qr(self):
        invoice = self.accept(self.create_move(INVOICE_NAME))
        html = self.env['ir.actions.report']._render_qweb_html('account.account_invoices', invoice.ids)[0].decode()
        self.assertIn(CUFE, html)
        self.assertIn('data:image/png;base64', html)
