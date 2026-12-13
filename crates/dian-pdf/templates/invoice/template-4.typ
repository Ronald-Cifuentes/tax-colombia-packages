#import "/mpdf.typ": *
#import "/invoice/parts.typ": *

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
  let extension = dec(line.line_extension_amount)
  let percent = if tax != none { number-format(tax.percent) } else { "0.00" }
  if line.description in aiu {
    (
      str(number), line.code, plain(line.description), "", "", number-format(line.price_amount),
      number-format(if tax != none { tax.tax_amount } else { 0 }), percent,
      number-format(discount), if charge != none { discount-percent(line, guarded: false) } else { "0.00" },
      number-format(quantity * dec(line.price_amount)),
    )
  } else {
    (
      str(number), line.code, description-cell(line, labels), ..if with-orders { (plain(line.purchase_order_number),) },
      number-format(quantity), line.unit_measure, number-format((extension + discount) / quantity),
      ..if tax != none { (number-format(dec(tax.tax_amount) / quantity), percent) } else { ("E", "") },
      ..if charge != none {
        (number-format(discount / quantity), discount-percent(line, guarded: false), number-format(quantity * dec(line.price_amount) - discount))
      } else {
        ("0.00", "0.00", number-format(quantity * dec(line.price_amount)))
      },
    )
  }
}

#let totals-rows(document, labels) = {
  let figures = amounts(document)
  let totals = document.totals
  let rows = (
    (labels.lines, str(document.lines.len())),
    (labels.base-total, number-format(totals.line_extension_amount)),
    (labels.taxes-total, number-format(figures.taxes)),
    (labels.withholdings-total, number-format(figures.withholdings)),
    (labels.line-discounts, number-format(figures.line-discounts)),
    (labels.global-discounts, number-format(figures.allowances)),
  )
  if totals.charge_total_amount != none and dec(totals.charge_total_amount) > 0 {
    for (index, charge) in document.allowance_charges.filter(charge => charge.charge_indicator).enumerate() {
      rows.push((if charge.reason != none { charge.reason } else { labels.global-charge + str(index + 1) }, number-format(charge.amount)))
    }
  }
  if figures.balance > 0 {
    rows.push((labels.balance, number-format(figures.balance)))
  }
  let invoiced = number-format(figures.payable + figures.balance)
  rows + ((labels.net, invoiced), ("Total Factura:", invoiced))
}

#let body(view) = {
  let document = view.document
  let labels = spanish
  let style = sheet(view)
  let export = document.export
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
      grid.cell(inset: (left: px(10), right: px(4), y: px(2)), label-table(payment-rows(document, labels) + if export != none { export-rows(export, labels) } else { () })),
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
    columns: 11 + int(with-orders),
    header: ("#", labels.code, labels.description, ..if with-orders { (nowrap(labels.purchase-order),) }, labels.quantity, "UM", nowrap(labels.unit-value), labels.tax, "%", labels.discount, "%", nowrap(labels.item-value)),
    aligns: (left, left, left) + (right,) * 9,
    rows: document.lines.enumerate().map(((index, line)) => line-cells(line, index + 1, labels, with-orders)),
  )
  empty-line(px(10), factor: 1)
  summary-tables(style, (labels.taxes, labels.withholdings, labels.totals), (40, 30, 30), (
    tax-section(document.taxes, labels, none),
    tax-section(document.withholdings, labels, none),
    (header: (labels.concept, labels.value), aligns: (left, right), rows: totals-rows(document, labels)),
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
    par(labels.words + ": " + if document.issuer.ica_rate != none { view.words.balance_in_pesos } else { view.words.balance } + labels.words-suffix)
    v(1.12 * px(10))
  })
  block(above: px(20), height: px(120), width: 100%, if document.payment_confirmation {
    par(text(style: "italic", (labels.report)(document.issuer.company.phone, document.issuer.company.email)))
  })
  signature-image()
}
