#import "/mpdf.typ": *
#import "/invoice/parts.typ": *

#let compact-table(rows) = {
  set text(size: px(7))
  label-table(rows)
}

#let information(document, labels) = {
  let party = document.counterparty
  let forms = document.payment_forms
  let first = first-form(document)
  let order = document.order_reference
  let paid = forms.len() > 0
  let left = (
    (labels.identification, party.identification_number + "-" + plain(party.dv)),
    (labels.customer, plain(party.name)),
    (labels.regime, party.regime),
    ..if paid { (("Medio de Pago:", forms.map(form => par(form.method)).join()),) },
  )
  let middle = (
    (labels.obligation, party.liabilities),
    (labels.address, plain(party.address)),
    (labels.city, city(party)),
    ..if order != none and order.id != none { ((labels.order-number, order.id),) },
    ..if paid { ((labels.term, plain(first.duration_measure) + " Días"),) },
  )
  let right = (
    (labels.telephone, plain(party.phone)),
    (labels.email, plain(party.email)),
    ..if paid { ((labels.payment-form, first.form),) },
    ..if order != none and order.issue_date != none { ((labels.order-date, order.issue_date),) },
    ..if paid { ((labels.due-date, plain(first.due_date)),) },
    ..if document.seller_name != none { ((labels.seller, document.seller_name),) },
  )
  set text(size: px(8))
  grid(
    columns: (22fr, 22fr, 22fr, 34fr),
    inset: (x: px(4), y: px(2)),
    compact-table(left),
    grid.cell(inset: (left: 0.5 * px(8), right: px(4), y: px(2)), compact-table(middle)),
    grid.cell(inset: (left: 0.5 * px(8), right: px(4), y: px(2)), compact-table(right)),
    align(center, block(inset: (x: px(4), y: px(2)), qr-image(px(80)))),
  )
}

#let description-cell(line, labels) = {
  par(plain(line.description))
  if line.notes != none {
    par(text(size: px(7), style: "italic", plain(line.notes)))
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
  let tax-amount = if tax != none { dec(tax.tax_amount) } else { decimal("0") }
  let discount = if charge != none { dec(charge.amount) } else { decimal("0") }
  let extension = dec(line.line_extension_amount)
  if line.description in aiu {
    (
      str(number), line.code, plain(line.description), "", "", number-format(line.price_amount), number-format(tax-amount),
      number-format(discount), if charge != none { discount-percent(line, guarded: false) } else { "0.00" },
      number-format(quantity * dec(line.price_amount)),
    )
  } else {
    (
      str(number), line.code, description-cell(line, labels), ..if with-orders { (plain(line.purchase_order_number),) },
      number-format(quantity), line.unit_measure, number-format((extension + discount) / quantity),
      if tax != none { number-format(tax-amount / quantity) } else { "E" },
      ..if charge != none {
        (number-format(discount / quantity), discount-percent(line, guarded: false), number-format(if tax != none { extension + tax-amount } else { extension }))
      } else {
        ("0.00", "0.00", number-format(quantity * (extension / quantity)))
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
  rows + ((labels.net, number-format(figures.due)), (labels.payable, number-format(figures.due)))
}

#let body(view) = {
  let document = view.document
  let labels = spanish
  let style = sheet(view)
  let with-orders = document.lines.any(line => line.purchase_order_number not in (none, ""))
  set text(size: style.body, ..line-box(style.body-line))
  information(document, labels)
  v(style.body * style.body-line - px(8))
  if document.health != none {
    health-tables(document, labels, style, ("provider", "contract", "payments"), (12, 25, 18), ("provider", "contract", "payments"))
    v(style.body * style.body-line)
  }
  sheet-table(
    style,
    columns: 10 + int(with-orders),
    proportional: style.proportional,
    header-size: px(7),
    header: ("#", labels.code, labels.description, ..if with-orders { (nowrap(labels.purchase-order),) }, labels.quantity, "UM", nowrap(labels.unit-value), labels.tax, labels.discount, "%", nowrap(labels.item-value)),
    aligns: (left, left, left) + (right,) * 8,
    rows: document.lines.enumerate().map(((index, line)) => line-cells(line, index + 1, labels, with-orders)),
  )
  v(style.body * style.body-line)
  summary-tables(style, (labels.taxes, labels.withholdings, labels.totals), (40, 30, 30), (
    tax-section(document.taxes, labels, none),
    tax-section(document.withholdings, labels, none),
    (header: (labels.concept, labels.value), aligns: (left, right), rows: totals-rows(document, labels)),
  ), title-size: px(7))
  v(-px(15) + 1.12 * 9pt + calc.max(1.12 * 9pt, 1.12 * style.body))
  align(right, par(labels.words + ": " + view.words.due + labels.words-suffix))
  v(1.12 * style.body)
  if document.notes != none {
    v(-px(8))
    css-box(padding: px(1), {
      set text(size: px(7))
      v(1.12 * px(7))
      par(labels.notes + plain(document.notes))
      v(1.12 * px(7))
    })
  }
  if document.head_note != none {
    v(px(1))
    align(center, text(size: px(7), par(plain(document.head_note))))
  }
}
