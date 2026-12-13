from odoo import fields, models

DOCUMENTS = [
    ('export', "Export invoices"),
    ('support', "Support documents"),
]


class AccountJournal(models.Model):
    _inherit = 'account.journal'

    l10n_co_apidian_resolution = fields.Char(
        string="DIAN Resolution",
        help="Resolution number sent with the documents of this journal when the API company has several "
             "resolutions for the same document type.",
    )
    l10n_co_apidian_document = fields.Selection(
        DOCUMENTS,
        string="DIAN Document",
        help="Export invoices are sent as DIAN export invoices; vendor bills of support document journals are "
             "support documents issued to sellers not obliged to invoice, and their refunds are adjustment notes.",
    )
