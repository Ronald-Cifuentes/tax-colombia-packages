#import "/mpdf.typ": *
#import "/credit-note/parts.typ": justified-notes, qr, rows-table, scaled-percent-grid

#let body(view) = {
  let document = view.document
  let company = document.issuer.company
  let party = document.counterparty
  let reference = document.billing_reference
  let cell = (left: px(4), right: px(4), top: px(2), bottom: px(2))
  scaled-percent-grid(
    (50, 35, 15),
    (
      rows-table((("EMISOR", ""), ("Documento ID:", company.identification_number), ("Nombre:", plain(company.name)), ("Codigo de Evento:", document.event.code), ("Nombre Evento:", document.event.name))),
      rows-table((("RECEPTOR", ""), ("Documento ID:", party.identification_number), ("Nombre:", plain(party.name)))),
      align(right, qr(px(150))),
    ),
    (cell, (..cell, left: px(10)), cell),
    (0pt, 0pt, px(150)),
    size: px(12),
  )
  html-table(columns: 1, header: ([
    #par("Referencia: " + reference.number)
    #par("CUDE: " + reference.unique_code)
  ],), rows: ())
  empty-line(px(10), factor: 1)
  v(px(10))
  css-box({
    v(1.12 * px(10))
    par("NOTAS:")
    v(1.12 * px(10))
    justified-notes(document)
    v(1.12 * px(9))
    empty-line(px(10), factor: 1)
  })
}
