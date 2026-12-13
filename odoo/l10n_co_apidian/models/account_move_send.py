from typing import Any

from odoo import _, api, models
from odoo.exceptions import UserError

from .apidian_document import ACCEPTED

EDI = 'l10n_co_apidian'


class AccountMoveSend(models.AbstractModel):
    _inherit = 'account.move.send'

    @api.model
    def _get_all_extra_edis(self) -> dict[str, dict[str, Any]]:
        return {
            **super()._get_all_extra_edis(),
            EDI: {'label': _("Send to the DIAN"), 'is_applicable': lambda move: move._l10n_co_apidian_pending()},
        }

    @api.model
    def _get_invoice_extra_attachments(self, move):
        return super()._get_invoice_extra_attachments(move) | move.l10n_co_apidian_attachment_id

    @api.model
    def _call_web_service_before_invoice_pdf_render(self, invoices_data):
        super()._call_web_service_before_invoice_pdf_render(invoices_data)
        for invoice, invoice_data in invoices_data.items():
            if EDI in invoice_data['extra_edis']:
                self._l10n_co_apidian_send_invoice(invoice, invoice_data)

    @api.model
    def _l10n_co_apidian_send_invoice(self, invoice: models.BaseModel, invoice_data: dict[str, Any]) -> None:
        try:
            errors = invoice._l10n_co_apidian_send()
        except UserError as error:
            errors = [str(error)]
        if invoice.l10n_co_apidian_state != ACCEPTED:
            invoice_data['error'] = {'error_title': _("The DIAN did not accept %s.", invoice.name), 'errors': errors}
