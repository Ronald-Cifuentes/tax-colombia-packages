#import "/mpdf.typ": *
#import "/invoice/parts.typ": *

#let legacy = spanish + (
  regime: "Regimen:",
  telephone: "Telefono:",
  order-number: "Numero Pedido:",
  description: "Descripcion",
  health: spanish.health + (start: "Inicio Periodo Facturacion:", end: "Fin Periodo Facturacion:", modality: "Modalidad Contratacion: "),
)

#let description-cell(line, labels) = {
  par(plain(line.description))
  if line.notes != none {
    par(text(size: px(7), style: "italic", "Nota: " + plain(line.notes)))
  }
  if line.lot_code != none or line.due_date != none {
    let parts = ()
    if line.lot_code != none { parts.push(labels.lot + " " + line.lot_code) }
    if line.due_date != none { parts.push(labels.expires + " " + line.due_date) }
    par(text(size: px(7), style: "italic", parts.join(" | ")))
  }
}

#let line-cells(line, number, labels, with-orders) = {
  let quantity = dec(line.quantity)
  let charge = line.allowance_charges.at(0, default: none)
  let tax = line.taxes.at(0, default: none)
  let discount = if charge != none { dec(charge.amount) } else { decimal("0") }
  let price = dec(line.price_amount)
  if line.description in aiu {
    (
      str(number), line.code, plain(line.description), "", "", number-format(price),
      number-format(if tax != none { tax.tax_amount } else { 0 }), number-format(discount), "", number-format(quantity * price),
    )
  } else {
    (
      "xx", line.code, description-cell(line, labels), ..if with-orders { (plain(line.purchase_order_number),) },
      number-format(quantity), line.unit_measure, number-format(if tax != none { price - dec(tax.tax_amount) / quantity } else { price }),
      if tax != none { number-format(tax.tax_amount) } else { "E" },
      ..if charge != none {
        (number-format(discount), discount-percent(line, guarded: false), number-format(quantity * price - discount))
      } else {
        ("0.00", "0.00", number-format(quantity * price))
      },
    )
  }
}

#let totals-rows(document, labels) = {
  let figures = amounts(document)
  let rows = (
    (labels.lines, str(document.lines.len())),
    (labels.base-total, number-format(document.totals.line_extension_amount)),
    (labels.taxes-total, number-format(figures.taxes)),
    (labels.withholdings-total, number-format(figures.withholdings)),
    ("Descuentos:", number-format(figures.allowances)),
  )
  if figures.balance > 0 {
    rows.push((labels.balance, number-format(figures.balance)))
  }
  let gross = if document.issuer.ica_rate != none { figures.allowances } else { decimal("0") }
  rows + (("Total Factura:", number-format(figures.due + gross)),)
}

#let words(view) = {
  let document = view.document
  if document.issuer.ica_rate == none {
    view.words.due
  } else if document.totals.allowance_total_amount != none {
    view.words.due_with_allowances
  } else {
    view.words.due_in_pesos
  }
}

#let body(view) = {
  let document = view.document
  let labels = legacy
  let style = sheet(view)
  let with-orders = document.lines.any(line => line.purchase_order_number not in (none, ""))
  if document.head_note != none {
    sheet-table(style, columns: 1, header: (plain(document.head_note),), rows: ())
  }
  {
    set text(size: px(10))
    grid(
      columns: (30fr, 40fr, 30fr),
      inset: (x: px(4), y: px(2)),
      label-table(customer-rows(document, labels)),
      grid.cell(inset: (left: px(10), right: px(4), y: px(2)), label-table(payment-rows(document, labels, guarded: false))),
      align(right, qr-image(px(150))),
    )
  }
  empty-line(px(10), factor: 1)
  if document.health != none {
    health-tables(document, labels, style, health-keys, health-widths, ("provider", "contract", "payments"))
    empty-line(px(10), factor: 1)
  }
  sheet-table(
    style,
    columns: 10 + int(with-orders),
    header: ("#", labels.code, labels.description, ..if with-orders { (nowrap(labels.purchase-order),) }, labels.quantity, "UM", nowrap(labels.unit-value), labels.tax, labels.discount, "%", nowrap(labels.item-value)),
    aligns: (left, left, left) + (right,) * 8,
    rows: document.lines.enumerate().map(((index, line)) => line-cells(line, index + 1, labels, with-orders)),
  )
  empty-line(px(10), factor: 1)
  summary-tables(style, (labels.taxes, labels.withholdings, labels.totals), (40, 30, 30), (
    tax-section(document.taxes, labels, none) + (aligns: (left,) * 4),
    tax-section(document.withholdings, labels, none) + (aligns: (left,) * 4),
    (header: (labels.concept, labels.value), aligns: (left, left), rows: totals-rows(document, labels)),
  ))
  empty-line(px(10), factor: 1)
  v(px(10))
  css-box({
    v(1.12 * px(10))
    par(labels.notes)
    v(1.12 * px(10))
    text(size: px(9), style: "italic", par(plain(document.notes)))
    v(1.12 * px(9))
    empty-line(px(10), factor: 1)
    v(1.12 * px(10))
    par(labels.words + ": " + words(view) + labels.words-suffix)
    v(1.12 * px(10))
  })
  block(above: px(20), height: px(120), width: 100%, if document.payment_confirmation {
    par(text(style: "italic", (labels.report)(document.issuer.company.phone, document.issuer.company.email)))
  })
}
