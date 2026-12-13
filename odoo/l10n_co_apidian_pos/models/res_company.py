from odoo import fields, models


class ResCompany(models.Model):
    _inherit = 'res.company'

    l10n_co_apidian_software_manufacturer = fields.Char(
        string="POS Software Manufacturer",
        help="Name of the manufacturer of the POS software, reported on electronic POS documents.",
    )
    l10n_co_apidian_software_business_name = fields.Char(string="POS Software Business Name")
    l10n_co_apidian_software_nit = fields.Char(string="POS Software Manufacturer NIT", help="NIT without check digit.")
    l10n_co_apidian_software_name = fields.Char(string="POS Software Name")
