#import "/mpdf.typ": *
#import "/credit-note/parts.typ": fitted-grid, issuer-lines, red
#import "/support/parts.typ": boxed

#let colons(date) = date.replace("-", ":")

#let event-number(document) = document.issuer.company.identification_number + "-" + document.billing_reference.number + "-" + document.event.code

#let header(view) = context {
  let document = view.document
  let logo = sys.inputs.at("logo", default: none)
  let minimums = (
    calc.max(measure(boxed(event-number(document), px(14))).width, measure(boxed("Fecha Emisión: " + colons(document.date), px(11))).width) + px(2),
    0pt,
    if logo != none { px(136) } else { 0pt },
  )
  let cell = (left: px(4), right: px(4), top: px(2), bottom: px(2))
  fitted-grid((25, 50, 25), (
    {
      set text(size: px(8), ..line-box(1.2))
      par[EVENTO ELECTRONICO No]
      empty-line(px(8))
      par(boxed(event-number(document), px(14)))
      empty-line(px(8))
      par(boxed("Fecha Emisión: " + colons(document.date), px(11)))
      empty-line(px(8))
      par("Fecha Validación DIAN: " + colons(document.date))
      par("Hora Validación DIAN: " + document.time)
    },
    issuer-lines(document, "REPRESENTACION GRAFICA DEL EVENTO ELECTRONICO"),
    if logo != none { image(logo, width: px(136)) },
  ), (cell, (left: px(10), right: px(10), top: 0pt, bottom: 0pt), cell), (center, center, right), minimums)
}
