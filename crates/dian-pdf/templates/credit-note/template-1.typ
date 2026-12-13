#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *

#let cells(line, number) = {
  let figures = line-figures(line)
  let price = dec(line.price_amount)
  (
    str(number),
    line.code,
    description-with-note(line),
    number-format(figures.quantity),
    line.unit_measure,
    number-format(if figures.taxed { price - figures.tax / figures.quantity } else { price }),
    number-format(figures.tax),
    number-format(figures.discount),
    number-format(figures.quantity * price - figures.discount),
  )
}

#let body(view) = note-body(
  view,
  accents: false,
  columns: ("#", "Código", "Descripcion", "Cantidad", "UM", "Val. Unit", "IVA/IC", "Dcto", "Val. Item"),
  cells: cells,
)
