from odoo import fields, models


class L10nCoApidianResponsibility(models.Model):
    _name = 'l10n_co_apidian.responsibility'
    _description = "DIAN fiscal responsibility"
    _order = 'code'
    _rec_names_search = ['code', 'name']

    code = fields.Char(required=True)
    name = fields.Char(required=True, translate=True)

    _code_unique = models.Constraint('unique(code)', "Each DIAN fiscal responsibility code exists once.")
