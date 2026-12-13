#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *

#let cells(line, number) = {
  let figures = line-figures(line)
  let second = line.taxes.at(1, default: none)
  (
    str(number),
    line.code,
    description-with-note(line),
    number-format(figures.quantity),
    line.unit_measure,
    number-format(figures.unit),
    if not figures.taxed { "E" } else if line.taxes.first().tax_id == 1 { number-format(figures.tax / figures.quantity) } else { "" },
    number-format(if second != none { dec(second.tax_amount) / figures.quantity } else { 0 }),
    number-format(figures.discount / figures.quantity),
    number-format(if figures.charged { figures.extension + figures.tax } else { figures.extension }),
  )
}

#let body(view) = note-body(
  view,
  columns: ("#", "Código", "Descripción", "Cantidad", "UM", "Val. Unit", "IVA", "IC", "Dcto", "Val. Item"),
  cells: cells,
  aligned: true,
  discounts: "split",
  total: dec(view.document.totals.payable_amount),
)
