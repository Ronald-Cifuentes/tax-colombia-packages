{
    'name': 'Colombia - DIAN Point of Sale Documents through apidian',
    'version': '1.0',
    'category': 'Accounting/Localizations/Point of Sale',
    'countries': ['co'],
    'summary': "POS electronic equivalent documents and their adjustment notes through an apidian-compatible API",
    'depends': [
        'l10n_co_apidian',
        'point_of_sale',
    ],
    'auto_install': True,
    'data': [
        'views/pos_order_receipt.xml',
        'views/pos_order_views.xml',
        'views/pos_payment_method_views.xml',
        'views/res_config_settings_views.xml',
    ],
    'author': 'Tax Colombia',
    'license': 'Other OSI approved licence',
}
