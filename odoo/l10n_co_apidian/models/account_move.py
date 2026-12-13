from typing import Any

from odoo import _, api, fields, models
from odoo.exceptions import UserError
from odoo.tools import float_repr, html2plaintext

from .apidian_document import ACCEPTED, DIAN_TRUE, DianAmounts, DianDocument, dian_messages

INVOICE = DianDocument(
    path='invoice',
    type_document_id=1,
    party='customer',
    lines='invoice_lines',
    totals='legal_monetary_totals',
)
EXPORT_INVOICE = DianDocument(
    path='invoice-export',
    type_document_id=2,
    party='customer',
    lines='invoice_lines',
    totals='legal_monetary_totals',
    export=True,
)
CREDIT_NOTE = DianDocument(
    path='credit-note',
    type_document_id=4,
    party='customer',
    lines='credit_note_lines',
    totals='legal_monetary_totals',
    origin='reversed_entry_id',
    concept='l10n_co_apidian_credit_concept',
    unreferenced_operation=8,
)
DEBIT_NOTE = DianDocument(
    path='debit-note',
    type_document_id=5,
    party='customer',
    lines='debit_note_lines',
    totals='requested_monetary_totals',
    origin='debit_origin_id',
    concept='l10n_co_apidian_debit_concept',
    unreferenced_operation=5,
)
SUPPORT_DOCUMENT = DianDocument(
    path='support-document',
    type_document_id=11,
    party='seller',
    lines='invoice_lines',
    totals='legal_monetary_totals',
    foreign_operation=24,
    per_operation=True,
)
SUPPORT_ADJUSTMENT = DianDocument(
    path='sd-credit-note',
    type_document_id=13,
    party='seller',
    lines='credit_note_lines',
    totals='legal_monetary_totals',
    origin='reversed_entry_id',
    concept='l10n_co_apidian_credit_concept',
    foreign_operation=24,
)
DOCUMENTS = {
    ('out_invoice', False): INVOICE,
    ('out_invoice', 'export'): EXPORT_INVOICE,
    ('in_invoice', 'support'): SUPPORT_DOCUMENT,
    ('in_refund', 'support'): SUPPORT_ADJUSTMENT,
}

ISSUER = 'issue'
RECEIVER = 'receive'
CLAIM = '031'
DEFAULT_PAYMENT_MEANS = '10'
DEFAULT_CREDIT_CONCEPT = '1'
DEFAULT_DEBIT_CONCEPT = '4'
ROLES = [(ISSUER, "Issued"), (RECEIVER, "Received")]
PAYMENT_MEANS = [
    (DEFAULT_PAYMENT_MEANS, "Cash"),
    ('20', "Check"),
    ('30', "Credit transfer"),
    ('31', "Debit transfer"),
    ('42', "Bank deposit"),
    ('47', "Bank debit transfer"),
    ('48', "Credit card"),
    ('49', "Debit card"),
    ('1', "Instrument not defined"),
    ('ZZZ', "Mutual agreement"),
]
CREDIT_CONCEPTS = [
    (DEFAULT_CREDIT_CONCEPT, "Partial return"),
    ('2', "Cancellation"),
    ('3', "Discount"),
    ('4', "Price adjustment"),
    ('5', "Other"),
    ('6', "Volume discount"),
]
DEBIT_CONCEPTS = [
    ('1', "Interest"),
    ('2', "Expenses"),
    ('3', "Value change"),
    (DEFAULT_DEBIT_CONCEPT, "Other"),
]
CLAIM_REASONS = [
    ('01', "Inconsistent document"),
    ('02', "Goods not delivered"),
    ('03', "Goods partially delivered"),
    ('04', "Service not rendered"),
]
EVENTS = [
    ('030', "Receipt acknowledged"),
    ('032', "Goods or services received"),
    ('033', "Accepted"),
    (CLAIM, "Claimed"),
]
COLOMBIA = 'CO'
CASH_PAYMENT = '1'
CREDIT_PAYMENT = '2'
RATE_DIGITS = 2
VALUE_ADDED_TAX = '01'
CONSUMPTION_TAX = '04'
PLASTIC_BAG_TAX = '22'
SOURCE_WITHHOLDING = '06'
VALUE_ADDED_WITHHOLDING = '05'
INDUSTRY_WITHHOLDING = '07'
EXPORT_INFORMATION = (
    'conveyance',
    'transport_document_type',
    'transport_document_number',
    'transporter_processor',
    'insurance_carrier',
)


class AccountMove(models.Model):
    _inherit = ['account.move', 'l10n_co_apidian.document']
    _name = 'account.move'

    l10n_co_apidian_role = fields.Selection(ROLES, string="DIAN Role", compute='_compute_l10n_co_apidian_role')
    l10n_co_apidian_payment_means = fields.Selection(
        PAYMENT_MEANS,
        string="DIAN Payment Means",
        default=DEFAULT_PAYMENT_MEANS,
    )
    l10n_co_apidian_credit_concept = fields.Selection(
        CREDIT_CONCEPTS,
        string="DIAN Credit Concept",
        default=DEFAULT_CREDIT_CONCEPT,
    )
    l10n_co_apidian_debit_concept = fields.Selection(
        DEBIT_CONCEPTS,
        string="DIAN Debit Concept",
        default=DEFAULT_DEBIT_CONCEPT,
    )
    l10n_co_apidian_claim_reason = fields.Selection(CLAIM_REASONS, string="DIAN Claim Reason")
    l10n_co_apidian_event = fields.Selection(EVENTS, string="RADIAN Event", copy=False, readonly=True)

    @api.depends('move_type', 'debit_origin_id', 'journal_id.l10n_co_apidian_document',
                 'company_id.l10n_co_apidian_url')
    def _compute_l10n_co_apidian_role(self):
        for move in self:
            if not move.company_id.l10n_co_apidian_url:
                move.l10n_co_apidian_role = False
            elif move._l10n_co_apidian_document():
                move.l10n_co_apidian_role = ISSUER
            else:
                move.l10n_co_apidian_role = RECEIVER if move.move_type == 'in_invoice' else False

    def _is_draft_disabled(self):
        return super()._is_draft_disabled() or self.l10n_co_apidian_state == ACCEPTED

    def _l10n_co_apidian_pending(self) -> bool:
        return self.l10n_co_apidian_role == ISSUER and self.l10n_co_apidian_state != ACCEPTED

    def _l10n_co_apidian_document(self) -> DianDocument | None:
        self.ensure_one()
        if self.move_type == 'out_invoice' and self.debit_origin_id:
            return DEBIT_NOTE
        if self.move_type == 'out_refund':
            return CREDIT_NOTE
        return DOCUMENTS.get((self.move_type, self.journal_id.l10n_co_apidian_document))

    def _l10n_co_apidian_date(self):
        return self.invoice_date

    def _l10n_co_apidian_numbering(self) -> tuple[str, int]:
        return self.sequence_prefix, self.sequence_number

    def _l10n_co_apidian_payload(self, document: DianDocument) -> dict[str, Any]:
        self.ensure_one()
        prefix, number = self._l10n_co_apidian_numbering()
        if prefix and not prefix.isalnum():
            raise UserError(_(
                "The number %s must be the DIAN prefix followed by the consecutive, e.g. SETP990000001.",
                self.name,
            ))
        base_lines = [
            base_line for base_line in self._get_rounded_base_and_tax_lines()[0] if not base_line['special_type']
        ]
        amounts = self._l10n_co_apidian_amounts(document, base_lines)
        payload = {
            'type_document_id': document.type_document_id,
            'number': number,
            'prefix': prefix,
            'resolution_number': self.journal_id.l10n_co_apidian_resolution,
            'date': fields.Date.to_string(self.invoice_date),
            'notes': html2plaintext(self.narration or ''),
            document.party: self.partner_id._l10n_co_apidian_party(self.company_id),
            'payment_form': self._l10n_co_apidian_payment_form(),
            **amounts.payload,
            **self._l10n_co_apidian_reference(document),
            **self._l10n_co_apidian_exchange(document, amounts),
        }
        return {key: value for key, value in payload.items() if value}

    def _l10n_co_apidian_payment_form(self) -> dict[str, Any]:
        company = self.company_id
        days = (self.invoice_date_due - self.invoice_date).days
        return {
            'payment_form_id': company._l10n_co_apidian_id('PaymentForm', CREDIT_PAYMENT if days else CASH_PAYMENT),
            'payment_method_id': company._l10n_co_apidian_id('PaymentMethod', self.l10n_co_apidian_payment_means),
            'payment_due_date': fields.Date.to_string(self.invoice_date_due),
            'duration_measure': str(days),
        }

    def _l10n_co_apidian_rate(self) -> str:
        return float_repr(1 / self.invoice_currency_rate, RATE_DIGITS)

    def _l10n_co_apidian_exchange(self, document: DianDocument, amounts: DianAmounts) -> dict[str, Any]:
        if document.export:
            return {
                'k_supplement': self._l10n_co_apidian_export_supplement(amounts),
                'deliveryterms': self.invoice_incoterm_id and {
                    'special_terms': self.incoterm_location or self.invoice_incoterm_id.name,
                    'loss_risk_responsibility_code': self.invoice_incoterm_id.code,
                    'loss_risk': self.invoice_incoterm_id.name,
                },
            }
        if self.currency_id == self.company_id.currency_id:
            return {}
        return {
            'idcurrency': self.company_id._l10n_co_apidian_id('TypeCurrency', self.currency_id.name),
            'calculationrate': self._l10n_co_apidian_rate(),
            'calculationratedate': fields.Date.to_string(self.invoice_date),
        }

    def _l10n_co_apidian_export_supplement(self, amounts: DianAmounts) -> dict[str, str]:
        currency = self.company_id.currency_id
        taxes = amounts.taxes
        tributes = amounts.tax_inclusive - amounts.line_extension
        named = sum(taxes.get(code, 0.0) for code in (VALUE_ADDED_TAX, CONSUMPTION_TAX, PLASTIC_BAG_TAX))
        totals = {
            'SubTotalCop': amounts.line_extension,
            'DescuentoDetalleCop': amounts.discounts,
            'RecargoDetalleCop': 0.0,
            'TotalBrutoFacturaCop': amounts.line_extension,
            'TotIvaCop': taxes.get(VALUE_ADDED_TAX, 0.0),
            'TotIncCop': taxes.get(CONSUMPTION_TAX, 0.0),
            'TotBolCop': taxes.get(PLASTIC_BAG_TAX, 0.0),
            'ImpOtroCop': tributes - named,
            'MntImpCop': tributes,
            'TotalNetoFacturaCop': amounts.tax_inclusive,
            'MntDctoCop': 0.0,
            'MntRcgoCop': 0.0,
            'VlrPagarCop': amounts.tax_inclusive,
            'ReteFueCop': taxes.get(SOURCE_WITHHOLDING, 0.0),
            'ReteIvaCop': taxes.get(VALUE_ADDED_WITHHOLDING, 0.0),
            'ReteIcaCop': taxes.get(INDUSTRY_WITHHOLDING, 0.0),
            'TotAnticiposCop': 0.0,
        }
        return {
            **dict.fromkeys(EXPORT_INFORMATION, ''),
            'responsible_incharge': self.invoice_user_id.name or '',
            'departure_place': self.company_id.city or '',
            'merchandise_origin_country': self.company_id.country_id.name or '',
            'destination': self.commercial_partner_id.country_id.name or '',
            'payment_means': self.invoice_payment_term_id.name or '',
            'observations': html2plaintext(self.narration or ''),
            'FctConvCop': self._l10n_co_apidian_rate(),
            'MonedaCop': currency.name,
            **{key: self._l10n_co_apidian_amount(currency, amount) for key, amount in totals.items()},
        }

    def _l10n_co_apidian_reference(self, document: DianDocument) -> dict[str, Any]:
        values = {}
        if document.concept:
            values['discrepancyresponsecode'] = int(self[document.concept])
        origin = self[document.origin] if document.origin else self.browse()
        if origin.l10n_co_apidian_cufe:
            values['billing_reference'] = {
                'number': origin.name,
                'uuid': origin.l10n_co_apidian_cufe,
                'issue_date': fields.Date.to_string(origin.invoice_date),
            }
        elif document.unreferenced_operation:
            values['type_operation_id'] = document.unreferenced_operation
        country = self.commercial_partner_id.country_code
        if document.foreign_operation and country and country != COLOMBIA:
            values['type_operation_id'] = document.foreign_operation
        return values

    def action_l10n_co_apidian_event(self):
        code = self.env.context['l10n_co_apidian_event']
        for move in self:
            company = move.company_id
            payload = {
                'event_id': company._l10n_co_apidian_id('Event', code),
                'document_reference': {'cufe': move.l10n_co_apidian_cufe},
            }
            if code == CLAIM:
                payload['type_rejection_id'] = company._l10n_co_apidian_id(
                    'TypeRejection', move.l10n_co_apidian_claim_reason,
                )
            result = move._l10n_co_apidian_result(company._l10n_co_apidian_request('POST', 'send-event-data', payload))
            messages = dian_messages(result)
            if result.get('IsValid') != DIAN_TRUE:
                raise UserError('\n'.join(messages))
            move.l10n_co_apidian_event = code
            move._l10n_co_apidian_log(messages)
