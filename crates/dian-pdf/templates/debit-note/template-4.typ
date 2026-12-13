#import "/mpdf.typ": *
#import "/debit-note/parts.typ": *
#import "/credit-note/template-2.typ": cells

#let body(view) = debit-body(
  view,
  customer: narrow-customer(view.document, accents: true, order-accents: true),
  columns: ("#", "Código", "Descripción", "Cantidad", "UM", "Val. Unit", "IVA", "IC", "Dcto", "Val. Item"),
  cells: cells,
  aligned: true,
  discounts: "split",
  total: dec(view.document.totals.payable_amount),
  words: view.words.payable,
)
