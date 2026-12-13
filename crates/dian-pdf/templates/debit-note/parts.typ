#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *

#let debit-totals(document, discounts: "single", charges: true, total: none) = {
  let totals = document.totals
  let sum = sums(document)
  let gross = gross-total(document)
  (
    ("Nro Lineas:", str(document.lines.len())),
    ("Base:", number-format(totals.line_extension_amount)),
    ("Impuestos:", number-format(sum.taxes)),
    ("Retenciones:", number-format(sum.withholdings)),
    ..if discounts == "split" {
      (("Descuentos En Lineas:", number-format(sum.line-discounts)), ("Descuentos Globales:", number-format(0)))
    } else {
      (("Descuentos:", number-format(totals.allowance_total_amount)),)
    },
    ..if charges { charge-rows(document) } else { () },
    ("Total Nota:", number-format(if total == none { gross.amount } else { total })),
  )
}

#let wide-customer(document) = {
  set text(size: px(10))
  grid(
    columns: (38fr, 24fr, 14fr, 24fr),
    inset: (x: px(4), y: px(2)),
    align: top,
    full-rows-table(customer-rows(document, accents: true)),
    grid.cell(inset: (left: px(10), right: px(4), y: px(2)), rows-table(payment-rows(document) + order-rows(document, accents: false) + health-period-rows(document, spanish) + account-rows(document))),
    grid.cell(inset: (left: px(10), right: px(4), y: px(2)), rows-table(order-rows(document, accents: true) + health-period-rows(document, spanish))),
    align(right, qr(px(150))),
  )
}

#let narrow-customer(document, accents: false, order-accents: false) = {
  set text(size: px(10))
  grid(
    columns: (auto, 40fr, 40fr, 30fr),
    inset: (x: px(4), y: px(2)),
    align: top,
    grid.cell(align: horizon, text(size: px(12), rows-table(customer-rows(document, accents: accents)))),
    grid.cell(inset: (left: px(10), right: px(4), y: px(2)), rows-table(payment-rows(document) + order-rows(document, accents: false) + health-period-rows(document, health-labels(accents)) + account-rows(document))),
    grid.cell(inset: (left: px(10), right: px(4), y: px(2)), rows-table(order-rows(document, accents: order-accents) + health-period-rows(document, health-labels(accents)))),
    align(right, qr(px(150))),
  )
}

#let debit-body(view, customer: none, columns: (), cells: none, accents: true, aligned: false, discounts: "single", charges: true, total: none, words: none) = {
  let document = view.document
  if document.head_note != none {
    html-table(columns: 1, header: (plain(document.head_note),), rows: ())
  }
  customer
  empty-line(px(10), factor: 1)
  padded-reference(document)
  health-section(document, accents)
  html-table(
    columns: columns.len(),
    proportional: true,
    header: columns,
    aligns: (left, left, left) + (right,) * (columns.len() - 3),
    rows: document.lines.enumerate().map(((index, line)) => cells(line, index + 1)),
  )
  empty-line(px(10), factor: 1)
  totals-section(document, debit-totals(document, discounts: discounts, charges: charges, total: total), aligned: aligned)
  empty-line(px(10), factor: 1)
  words-section(document, words)
  empty-line(px(10), factor: 1)
  debit-confirmation(document)
}
