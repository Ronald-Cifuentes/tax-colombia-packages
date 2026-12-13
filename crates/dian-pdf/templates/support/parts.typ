#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *

#let boxed(body, size) = context {
  let content = text(size: size, weight: "bold", fill: red, body)
  box(width: measure(content).width, stroke: px(1) + black, outset: (x: px(0.7), top: px(0.5)), content)
}

#let support-header(view, title, representation, accents: true) = {
  let document = view.document
  grid(
    columns: (25fr, 50fr, 25fr),
    inset: (x: px(4), y: px(2)),
    align: top,
    align(center, {
      set text(size: px(8), ..line-box(1.2))
      par(title)
      empty-line(px(8))
      par(boxed(document.prefix + " - " + document.number, px(14)))
      empty-line(px(8))
      par(boxed("Fecha Emisión: " + document.date, px(11)))
      empty-line(px(8))
      par("Fecha Validación DIAN: " + document.date)
      par("Hora Validación DIAN: " + document.time)
    }),
    grid.cell(inset: (x: px(10), y: 0pt), align(center, issuer-lines(document, representation, accents: accents, resolution: true))),
    align(right, logo(fit: (px(136), px(60)))),
  )
}

#let supplier-rows(document, accents: true) = customer-rows(document, accents: accents, check-digit: false).enumerate().map(((index, row)) => if index == 1 { ("Proveedor:", row.at(1)) } else { row })

#let support-cells(line, number, style) = {
  let figures = line-figures(line)
  let charge = line.allowance_charges.at(0, default: none)
  let percent = if charge != none and dec(charge.base_amount) != 0 { number-format(dec(charge.amount) * 100 / dec(charge.base_amount)) } else { "0.00" }
  let price = dec(line.price_amount)
  if line.description in ("Administración", "Imprevisto", "Utilidad") {
    return (
      str(number), align(right, line.code), plain(line.description), "", "", number-format(price), number-format(figures.tax),
      number-format(figures.discount), number-format(figures.quantity * price), "",
    )
  }
  let head = (str(number), line.code, description-with-note(line), number-format(figures.quantity), line.unit_measure)
  if style == "price" {
    return head + (
      number-format(if figures.taxed { price - figures.tax / figures.quantity } else { price }),
      if figures.taxed { number-format(figures.tax) } else { "E" },
      number-format(figures.discount),
      if charge != none { percent } else { "0.00" },
      number-format(figures.quantity * price),
    )
  }
  head + (
    number-format(figures.unit),
    if figures.taxed { number-format(figures.tax / figures.quantity) } else { "E" },
    number-format(figures.discount / figures.quantity),
    if charge != none { percent } else { "0.00" },
    number-format(if figures.charged or style == "taxed" { figures.extension + figures.tax } else { figures.quantity * figures.extension }),
  )
}

#let support-body(view, accents: true, style: "unit", aligned: true, net: false) = {
  let document = view.document
  let totals = document.totals
  let sum = sums(document)
  let gross = gross-total(document)
  let ica = document.issuer.ica_rate != none
  let total = if ica { gross.amount } else if net { dec(totals.payable_amount) - sum.withholdings } else { dec(totals.payable_amount) }
  let words = if ica { view.words.gross } else if net { view.words.net } else { view.words.payable }
  if document.head_note != none {
    html-table(columns: 1, header: (plain(document.head_note),), rows: ())
  }
  let cell = (left: px(4), right: px(4), top: px(2), bottom: px(2))
  percent-grid(
    (30, 40, 30),
    (rows-table(supplier-rows(document, accents: accents)), rows-table(payment-rows(document) + account-rows(document)), align(right, qr(px(150)))),
    (cell, (..cell, left: px(10)), cell),
  )
  empty-line(px(10), factor: 1)
  health-section(document, accents)
  html-table(
    columns: 10,
    proportional: true,
    header: ("#", "Código", if accents { "Descripción" } else { "Descripcion" }, "Cantidad", "UM", "Val. Unit", "IVA/IC", "Dcto", "%", "Val. Item"),
    aligns: (left, left, left) + (right,) * 7,
    rows: document.lines.enumerate().map(((index, line)) => support-cells(line, index + 1, style)),
  )
  empty-line(px(10), factor: 1)
  totals-section(document, (
    ("Nro Lineas:", str(document.lines.len())),
    ("Base:", number-format(totals.line_extension_amount)),
    ("Impuestos:", number-format(sum.taxes)),
    ("Retenciones:", number-format(sum.withholdings)),
    ("Descuentos:", number-format(totals.allowance_total_amount)),
    ("Total Factura:", number-format(total)),
  ), aligned: aligned, widths: (40fr, 30fr, 30fr))
  empty-line(px(10), factor: 1)
  v(px(10))
  css-box({
    v(1.12 * px(10))
    par("NOTAS:")
    v(1.12 * px(10))
    justified-notes(document)
    v(1.12 * px(9))
    empty-line(px(10), factor: 1)
    v(1.12 * px(10))
    par("SON: " + words + " M/CTE*********.")
    v(1.12 * px(10))
  })
  v(px(20))
  block(height: px(120), width: 100%, {
    if document.payment_confirmation {
      text(style: "italic", par("SE INFORMARA EL PAGO AL TELEFONO " + document.counterparty.phone + " o al e-mail " + document.counterparty.email))
    }
  })
}
