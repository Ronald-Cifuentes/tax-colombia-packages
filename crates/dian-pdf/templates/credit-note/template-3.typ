#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *

#let cells(line, number) = {
  let figures = line-figures(line)
  (
    str(number),
    line.code,
    description-with-note(line),
    number-format(figures.quantity),
    line.unit_measure,
    number-format(figures.unit),
    if figures.taxed { number-format(figures.tax / figures.quantity) } else { "E" },
    number-format(figures.discount / figures.quantity),
    number-format(figures.extension + figures.tax),
  )
}

#let body(view) = note-body(
  view,
  accents: false,
  columns: ("#", "Código", "Descripcion", "Cantidad", "UM", "Val. Unit", "IVA/IC", "Dcto", "Val. Item"),
  cells: cells,
)
