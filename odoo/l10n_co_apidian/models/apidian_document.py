from base64 import b64decode
from collections import defaultdict
from dataclasses import dataclass
from typing import Any, NamedTuple

from markupsafe import Markup

from odoo import _, fields, models
from odoo.exceptions import UserError
from odoo.tools import float_repr

ACCEPTED = 'accepted'
REJECTED = 'rejected'
STATES = [(ACCEPTED, "Accepted"), (REJECTED, "Rejected")]
DIAN_TRUE = 'true'
CONTRIBUTOR_STANDARD = '999'
COMMERCIAL_VALUE = '01'
PER_OPERATION = '1'
BASE_QUANTITY = '1'
QUANTITY_DIGITS = 6
PERCENT_DIGITS = 4
FIXED = 'fixed'
CURRENCY_SUFFIX = '_currency'
WITHHOLDINGS = ('05', '06', '07')


@dataclass(frozen=True)
class DianDocument:
    path: str
    type_document_id: int
    party: str
    lines: str
    totals: str
    origin: str = ''
    concept: str = ''
    unreferenced_operation: int = 0
    foreign_operation: int = 0
    per_operation: bool = False
    export: bool = False


class TaxKey(NamedTuple):
    code: str
    rate: float
    unit: str


@dataclass(frozen=True)
class DianAmounts:
    payload: dict[str, Any]
    taxes: dict[str, float]
    line_extension: float
    tax_inclusive: float
    discounts: float


def dian_tax_key(base_line: dict[str, Any], tax_data: dict[str, Any] | None) -> TaxKey | None:
    tax = tax_data and tax_data['tax']
    if not tax or not tax.l10n_co_apidian_code:
        return None
    unit = base_line['product_uom_id']._get_unece_code() if tax.amount_type == FIXED else ''
    return TaxKey(tax.l10n_co_apidian_code, abs(tax.amount), unit)


def is_tribute(key: TaxKey | None) -> bool:
    return bool(key) and key.code not in WITHHOLDINGS


def line_amount(base_line: dict[str, Any], suffix: str) -> float:
    tax_details = base_line['tax_details']
    return tax_details[f'total_excluded{suffix}'] + tax_details[f'delta_total_excluded{suffix}']


def dian_messages(result: dict[str, Any]) -> list[str]:
    errors = (result.get('ErrorMessage') or {}).get('string', [])
    candidates = [
        result.get('StatusDescription'),
        result.get('StatusMessage'),
        *(errors if isinstance(errors, list) else [errors]),
    ]
    return [message for message in candidates if isinstance(message, str) and message]


class L10nCoApidianDocument(models.AbstractModel):
    _name = 'l10n_co_apidian.document'
    _description = "Document sent to the DIAN through an apidian-compatible API"
    _l10n_co_apidian_line_label = 'name'

    l10n_co_apidian_state = fields.Selection(STATES, string="DIAN Status", copy=False, readonly=True)
    l10n_co_apidian_cufe = fields.Char(string="CUFE/CUDE/CUDS", copy=False)
    l10n_co_apidian_qr = fields.Char(string="DIAN QR", copy=False, readonly=True)
    l10n_co_apidian_pdf_name = fields.Char(string="DIAN PDF", copy=False, readonly=True)
    l10n_co_apidian_attachment_id = fields.Many2one(
        'ir.attachment',
        string="DIAN Attached Document",
        copy=False,
        readonly=True,
    )

    def _l10n_co_apidian_currency(self, document: DianDocument) -> models.BaseModel:
        return self.company_id.currency_id if document.export else self.currency_id

    def _l10n_co_apidian_amount(self, currency: models.BaseModel, amount: float) -> str:
        return float_repr(currency.round(amount), currency.decimal_places)

    def _l10n_co_apidian_amounts(self, document: DianDocument, base_lines: list[dict[str, Any]]) -> DianAmounts:
        account_tax = self.env['account.tax']
        currency = self._l10n_co_apidian_currency(document)
        suffix = '' if document.export else CURRENCY_SUFFIX
        lines_taxes = account_tax._aggregate_base_lines_tax_details(base_lines, dian_tax_key)
        document_taxes = {
            key: values
            for key, values in account_tax._aggregate_base_lines_aggregated_values(lines_taxes).items()
            if key
        }
        taxes = defaultdict(float)
        for key, values in document_taxes.items():
            taxes[key.code] += abs(values[f'tax_amount{suffix}'])
        line_extension = sum(line_amount(base_line, suffix) for base_line in base_lines)
        tax_exclusive = sum(
            line_amount(base_line, suffix) for base_line, line_taxes in lines_taxes if any(map(is_tribute, line_taxes))
        )
        tax_inclusive = line_extension + sum(amount for code, amount in taxes.items() if code not in WITHHOLDINGS)
        lines = [self._l10n_co_apidian_line(document, base_line, line_taxes) for base_line, line_taxes in lines_taxes]
        return DianAmounts(
            payload={
                document.lines: [values for values, _discount in lines],
                'tax_totals': [
                    self._l10n_co_apidian_tax(document, key, values, values['base_line_x_taxes_data'])
                    for key, values in document_taxes.items()
                    if is_tribute(key)
                ],
                'with_holding_tax_total': [
                    self._l10n_co_apidian_tax(document, key, values, values['base_line_x_taxes_data'])
                    for key, values in document_taxes.items()
                    if not is_tribute(key)
                ],
                document.totals: {
                    'line_extension_amount': self._l10n_co_apidian_amount(currency, line_extension),
                    'tax_exclusive_amount': self._l10n_co_apidian_amount(currency, tax_exclusive),
                    'tax_inclusive_amount': self._l10n_co_apidian_amount(currency, tax_inclusive),
                    'payable_amount': self._l10n_co_apidian_amount(currency, tax_inclusive),
                },
            },
            taxes=dict(taxes),
            line_extension=line_extension,
            tax_inclusive=tax_inclusive,
            discounts=sum(discount for _values, discount in lines),
        )

    def _l10n_co_apidian_line(self, document: DianDocument, base_line: dict[str, Any],
                              taxes: dict[Any, dict[str, Any]]) -> tuple[dict[str, Any], float]:
        record = base_line['record']
        product = base_line['product_id']
        company = self.company_id
        currency = self._l10n_co_apidian_currency(document)
        suffix = '' if document.export else CURRENCY_SUFFIX
        quantity = base_line['quantity']
        amount = line_amount(base_line, suffix)
        if quantity <= 0 or currency.compare_amounts(amount, 0) < 0:
            raise UserError(_("The line %s must have a positive quantity and amount.", record.display_name))
        values = {
            'unit_measure_id': company._l10n_co_apidian_id(
                'UnitMeasure', base_line['product_uom_id']._get_unece_code(),
            ),
            'invoiced_quantity': float_repr(quantity, QUANTITY_DIGITS),
            'line_extension_amount': self._l10n_co_apidian_amount(currency, amount),
            'free_of_charge_indicator': currency.is_zero(amount),
            'tax_totals': [
                self._l10n_co_apidian_tax(document, key, tax_values, [(base_line, [])])
                for key, tax_values in taxes.items()
                if is_tribute(key)
            ],
            'description': record[self._l10n_co_apidian_line_label] or product.display_name,
            'code': product.default_code or str(product.id or record.id),
            'type_item_identification_id': company._l10n_co_apidian_id('TypeItemIdentification', CONTRIBUTOR_STANDARD),
            'base_quantity': BASE_QUANTITY,
        }
        if document.per_operation:
            values['type_generation_transmition_id'] = company._l10n_co_apidian_id(
                'TypeGenerationTransmition', PER_OPERATION,
            )
            values['start_date'] = fields.Date.to_string(self._l10n_co_apidian_date())
        if values['free_of_charge_indicator']:
            values['reference_price_id'] = company._l10n_co_apidian_id('ReferencePrice', COMMERCIAL_VALUE)
            values['price_amount'] = self._l10n_co_apidian_amount(currency, company.currency_id._convert(
                product.lst_price, currency, company, self._l10n_co_apidian_date(),
            ))
            return values, 0.0
        raw_amount = base_line['tax_details'][f'raw_total_excluded{suffix}']
        gross = currency.round(raw_amount / (1 - base_line['discount'] / 100))
        values['price_amount'] = self._l10n_co_apidian_amount(currency, gross / quantity)
        discount = gross - amount
        if not currency.is_zero(discount):
            values['allowance_charges'] = [{
                'charge_indicator': False,
                'allowance_charge_reason': _("Discount"),
                'amount': self._l10n_co_apidian_amount(currency, discount),
                'base_amount': self._l10n_co_apidian_amount(currency, gross),
            }]
        return values, discount

    def _l10n_co_apidian_tax(self, document: DianDocument, key: TaxKey, values: dict[str, Any],
                             base_lines: list[tuple[dict[str, Any], Any]]) -> dict[str, Any]:
        company = self.company_id
        currency = self._l10n_co_apidian_currency(document)
        suffix = '' if document.export else CURRENCY_SUFFIX
        tax_amount = abs(values[f'tax_amount{suffix}'])
        tax = {
            'tax_id': company._l10n_co_apidian_id('Tax', key.code),
            'tax_amount': self._l10n_co_apidian_amount(currency, tax_amount),
        }
        if key.unit:
            quantity = sum(abs(base_line['quantity']) for base_line, _taxes in base_lines)
            return {
                **tax,
                'taxable_amount': self._l10n_co_apidian_amount(currency, 0.0),
                'unit_measure_id': company._l10n_co_apidian_id('UnitMeasure', key.unit),
                'per_unit_amount': self._l10n_co_apidian_amount(currency, tax_amount / quantity),
                'base_unit_measure': float_repr(quantity, QUANTITY_DIGITS),
            }
        return {
            **tax,
            'taxable_amount': self._l10n_co_apidian_amount(currency, abs(values[f'base_amount{suffix}'])),
            'percent': float_repr(key.rate, PERCENT_DIGITS),
        }

    def _l10n_co_apidian_send(self) -> list[str]:
        self.ensure_one()
        document = self._l10n_co_apidian_document()
        payload = self._l10n_co_apidian_payload(document)
        return self._l10n_co_apidian_record(self.company_id._l10n_co_apidian_request('POST', document.path, payload))

    def _l10n_co_apidian_result(self, response: dict[str, Any]) -> dict[str, Any]:
        try:
            body = response['ResponseDian']['Envelope']['Body']
            return next(iter(next(iter(body.values())).values()))
        except (AttributeError, KeyError, StopIteration, TypeError) as error:
            raise UserError(_("Unexpected DIAN API response: %s", response.get('message', response))) from error

    def _l10n_co_apidian_record(self, response: dict[str, Any]) -> list[str]:
        result = self._l10n_co_apidian_result(response)
        messages = dian_messages(result)
        accepted = result.get('IsValid') == DIAN_TRUE
        key = result.get('XmlDocumentKey')
        values = {
            'l10n_co_apidian_state': ACCEPTED if accepted else REJECTED,
            'l10n_co_apidian_cufe': key if isinstance(key, str) else self.l10n_co_apidian_cufe,
            'l10n_co_apidian_qr': response.get('QRStr', self.l10n_co_apidian_qr),
            'l10n_co_apidian_pdf_name': response.get('urlinvoicepdf', self.l10n_co_apidian_pdf_name),
        }
        if accepted and not self.l10n_co_apidian_attachment_id:
            values['l10n_co_apidian_attachment_id'] = self._l10n_co_apidian_attach(
                response.get('urlinvoiceattached') or f'{self.name}.xml',
                response['attacheddocument'],
            ).id
        self.write(values)
        self._l10n_co_apidian_log(messages)
        return messages

    def _l10n_co_apidian_attach(self, name: str, content: str) -> models.BaseModel:
        return self.env['ir.attachment'].create({
            'name': name,
            'res_model': self._name,
            'res_id': self.id,
            'raw': b64decode(content),
        })

    def _l10n_co_apidian_log(self, messages: list[str]) -> None:
        self.message_post(body=Markup('<br/>').join([_("DIAN response:"), *messages]))

    def action_l10n_co_apidian_send(self):
        for record in self:
            record._l10n_co_apidian_send()

    def action_l10n_co_apidian_status(self):
        for record in self:
            record._l10n_co_apidian_record(
                record.company_id._l10n_co_apidian_request('POST', f'status/document/{record.l10n_co_apidian_cufe}'),
            )

    def action_l10n_co_apidian_pdf(self):
        for record in self:
            company = record.company_id
            nit = company.partner_id._l10n_co_apidian_identification()[0]
            response = company._l10n_co_apidian_request(
                'GET', f'download/{nit}/{record.l10n_co_apidian_pdf_name}/BASE64',
            )
            attachment = record._l10n_co_apidian_attach(record.l10n_co_apidian_pdf_name, response['filebase64'])
            record.message_post(attachment_ids=attachment.ids)

    def action_l10n_co_apidian_email(self):
        for record in self:
            prefix, number = record._l10n_co_apidian_numbering()
            response = record.company_id._l10n_co_apidian_request(
                'POST', 'send-email', {'prefix': prefix, 'number': str(number)},
            )
            record.message_post(body=response['message'])
