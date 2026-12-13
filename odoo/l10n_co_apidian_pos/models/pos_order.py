from datetime import UTC, datetime
from typing import Any
from zoneinfo import ZoneInfo

from odoo import _, api, fields, models
from odoo.exceptions import UserError

from odoo.addons.l10n_co_apidian.models.account_move import CASH_PAYMENT, CREDIT_PAYMENT, DEFAULT_PAYMENT_MEANS
from odoo.addons.l10n_co_apidian.models.apidian_document import ACCEPTED, DianDocument

POS_DOCUMENT = DianDocument(
    path='eqdoc',
    type_document_id=15,
    party='customer',
    lines='invoice_lines',
    totals='legal_monetary_totals',
)
POS_ADJUSTMENT = DianDocument(
    path='credit-note',
    type_document_id=26,
    party='customer',
    lines='credit_note_lines',
    totals='legal_monetary_totals',
)
COLOMBIAN_TIME = ZoneInfo('America/Bogota')
TIME_FORMAT = '%H:%M:%S'
PAID_STATES = ('paid', 'done')
PAY_LATER = 'pay_later'
NO_DURATION = '0'
PARTIAL_RETURN = 1
FINAL_CONSUMER_IDENTIFICATION = '222222222222'
FINAL_CONSUMER_NAME = 'Consumidor final'
CITIZENSHIP_CARD = '13'
NATURAL_PERSON = '2'
NO_POINTS = '0'
CASH_REGISTER_TYPE = 'POS'
SOFTWARE_MANUFACTURER = {
    'name': 'l10n_co_apidian_software_manufacturer',
    'business_name': 'l10n_co_apidian_software_business_name',
    'identification_number': 'l10n_co_apidian_software_nit',
    'software_name': 'l10n_co_apidian_software_name',
}


class PosOrder(models.Model):
    _inherit = ['pos.order', 'l10n_co_apidian.document']
    _name = 'pos.order'
    _l10n_co_apidian_line_label = 'full_product_name'

    l10n_co_apidian_prefix = fields.Char(string="DIAN Prefix", copy=False, readonly=True)
    l10n_co_apidian_number = fields.Integer(string="DIAN Number", copy=False, readonly=True)
    l10n_co_apidian_sendable = fields.Boolean(compute='_compute_l10n_co_apidian_sendable')

    @api.depends('state', 'to_invoice', 'is_refund', 'amount_total', 'l10n_co_apidian_state',
                 'company_id.l10n_co_apidian_url', 'config_id.l10n_co_apidian_sequence_id',
                 'config_id.l10n_co_apidian_refund_sequence_id')
    def _compute_l10n_co_apidian_sendable(self):
        for order in self:
            order.l10n_co_apidian_sendable = order._l10n_co_apidian_pending()

    def _l10n_co_apidian_pending(self) -> bool:
        return bool(
            self.company_id.l10n_co_apidian_url
            and self._l10n_co_apidian_sequence()
            and self.state in PAID_STATES
            and not self.to_invoice
            and self.l10n_co_apidian_state != ACCEPTED
        )

    def _l10n_co_apidian_sequence(self) -> models.BaseModel:
        config = self.config_id
        if self.is_refund_or_negative():
            return config.l10n_co_apidian_refund_sequence_id
        return config.l10n_co_apidian_sequence_id

    def _l10n_co_apidian_document(self) -> DianDocument:
        return POS_ADJUSTMENT if self.is_refund_or_negative() else POS_DOCUMENT

    def _l10n_co_apidian_moment(self) -> datetime:
        return self.date_order.replace(tzinfo=UTC).astimezone(COLOMBIAN_TIME)

    def _l10n_co_apidian_date(self):
        return self._l10n_co_apidian_moment().date()

    def _l10n_co_apidian_numbering(self) -> tuple[str, int]:
        if not self.l10n_co_apidian_number:
            sequence = self._l10n_co_apidian_sequence()
            prefix, suffix = sequence._get_prefix_suffix()
            consecutive = sequence.next_by_id().removeprefix(prefix).removesuffix(suffix)
            self.write({'l10n_co_apidian_prefix': prefix, 'l10n_co_apidian_number': int(consecutive)})
        return self.l10n_co_apidian_prefix or '', self.l10n_co_apidian_number

    def _l10n_co_apidian_payload(self, document: DianDocument) -> dict[str, Any]:
        self.ensure_one()
        account_tax = self.env['account.tax']
        base_lines = self.lines._prepare_base_lines_for_taxes_computation()
        account_tax._add_tax_details_in_base_lines(base_lines, self.company_id)
        account_tax._round_base_lines_tax_details(base_lines, self.company_id)
        amounts = self._l10n_co_apidian_amounts(document, base_lines)
        customer = self._l10n_co_apidian_customer()
        details = (
            self._l10n_co_apidian_adjustment()
            if self.is_refund_or_negative()
            else self._l10n_co_apidian_ticket(amounts.line_extension, customer)
        )
        prefix, number = self._l10n_co_apidian_numbering()
        moment = self._l10n_co_apidian_moment()
        payload = {
            'type_document_id': document.type_document_id,
            'number': number,
            'prefix': prefix,
            'date': fields.Date.to_string(moment.date()),
            'time': moment.strftime(TIME_FORMAT),
            'customer': customer,
            'payment_form': self._l10n_co_apidian_payment_forms(),
            **amounts.payload,
            **details,
        }
        return {key: value for key, value in payload.items() if value}

    def _l10n_co_apidian_customer(self) -> dict[str, Any]:
        if self.partner_id:
            return self.partner_id._l10n_co_apidian_party(self.company_id)
        company = self.company_id
        return {
            'identification_number': FINAL_CONSUMER_IDENTIFICATION,
            'type_document_identification_id': company._l10n_co_apidian_id(
                'TypeDocumentIdentification', CITIZENSHIP_CARD,
            ),
            'type_organization_id': company._l10n_co_apidian_id('TypeOrganization', NATURAL_PERSON),
            'name': FINAL_CONSUMER_NAME,
        }

    def _l10n_co_apidian_payment_forms(self) -> list[dict[str, Any]]:
        company = self.company_id
        date = fields.Date.to_string(self._l10n_co_apidian_date())
        return [
            {
                'payment_form_id': company._l10n_co_apidian_id(
                    'PaymentForm', CREDIT_PAYMENT if method.type == PAY_LATER else CASH_PAYMENT,
                ),
                'payment_method_id': company._l10n_co_apidian_id('PaymentMethod', method.l10n_co_apidian_payment_means),
                'payment_due_date': date,
                'duration_measure': NO_DURATION,
            }
            for method in self.payment_ids.payment_method_id
        ]

    def _l10n_co_apidian_ticket(self, subtotal: float, customer: dict[str, Any]) -> dict[str, Any]:
        return {
            'cash_information': {
                'plate_number': self.config_id.name,
                'location': self.company_id.city or '',
                'cashier': self.user_id.name,
                'cash_type': CASH_REGISTER_TYPE,
                'sales_code': self.pos_reference or self.name,
                'subtotal': self._l10n_co_apidian_amount(self.currency_id, subtotal),
            },
            'software_manufacturer': self._l10n_co_apidian_software_manufacturer(),
            'buyer_benefits': {
                'code': customer['identification_number'],
                'name': customer['name'],
                'points': NO_POINTS,
            },
        }

    def _l10n_co_apidian_software_manufacturer(self) -> dict[str, str]:
        company = self.company_id
        manufacturer = {key: company[field] for key, field in SOFTWARE_MANUFACTURER.items()}
        if not all(manufacturer.values()):
            raise UserError(_(
                "Set the POS software manufacturer, its business name, its NIT and the software name in the "
                "point of sale settings of %s before sending POS documents to the DIAN.",
                company.name,
            ))
        return manufacturer

    def _l10n_co_apidian_adjustment(self) -> dict[str, Any]:
        origin = self.refunded_order_id
        if not origin.l10n_co_apidian_cufe:
            raise UserError(_("The order refunded by %s has no CUDE from the DIAN.", self.name))
        return {
            'is_eqdoc': True,
            'discrepancyresponsecode': PARTIAL_RETURN,
            'billing_reference': {
                'number': f'{origin.l10n_co_apidian_prefix or ""}{origin.l10n_co_apidian_number}',
                'uuid': origin.l10n_co_apidian_cufe,
                'issue_date': fields.Date.to_string(origin._l10n_co_apidian_date()),
                'type_document_id': POS_DOCUMENT.type_document_id,
            },
        }

    def _l10n_co_apidian_send_safely(self) -> None:
        try:
            self._l10n_co_apidian_send()
        except UserError as error:
            self._l10n_co_apidian_log([str(error)])

    def _process_saved_order(self, draft):
        order_id = super()._process_saved_order(draft)
        if self._l10n_co_apidian_pending():
            self._l10n_co_apidian_send_safely()
        return order_id

    def _prepare_invoice_vals(self):
        values = super()._prepare_invoice_vals()
        main_payment = self.payment_ids.sorted(lambda payment: abs(payment.amount))[-1:]
        values['l10n_co_apidian_payment_means'] = (
            main_payment.payment_method_id.l10n_co_apidian_payment_means or DEFAULT_PAYMENT_MEANS
        )
        return values

    def order_receipt_generate_data(self, basic_receipt=False):
        data = super().order_receipt_generate_data(basic_receipt)
        data['extra_data']['l10n_co_apidian'] = self.l10n_co_apidian_state == ACCEPTED and {
            'number': f'{self.l10n_co_apidian_prefix or ""}{self.l10n_co_apidian_number}',
            'cude': self.l10n_co_apidian_cufe,
            'qr': self._order_receipt_generate_qr_code(self.l10n_co_apidian_qr),
        }
        return data
