#import "/mpdf.typ": *
#import "/debit-note/parts.typ": *
#import "/credit-note/template-1.typ": cells

#let body(view) = debit-body(
  view,
  customer: narrow-customer(view.document),
  accents: false,
  columns: ("#", "Código", "Descripcion", "Cantidad", "UM", "Val. Unit", "IVA/IC", "Dcto", "Val. Item"),
  cells: cells,
  words: view.words.gross,
)
