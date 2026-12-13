#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *
#import "/support-credit-note/parts.typ": adjustment-body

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
    number-format(if figures.charged { figures.extension + figures.tax } else { figures.extension }),
  )
}

#let body(view) = adjustment-body(view, cells, accents: true, aligned: true, supplier: true)
