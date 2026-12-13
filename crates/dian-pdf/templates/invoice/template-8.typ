#import "/invoice/parts.typ": english
#import "/invoice/template-2.typ": classic

#let body(view) = classic(view, english, view.words.due_in_english, view.words.due_in_foreign_currency_in_english)
