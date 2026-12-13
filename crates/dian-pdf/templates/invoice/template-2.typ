#import "/mpdf.typ": *
#import "/invoice/parts.typ": *

#let usd-cell(value, usd) = table.cell(fill: rgb(194, 241, 194), number-format(value / usd))

#let description-cell(line, labels) = {
  par(plain(line.description))
  if line.notes != none {
    par(text(size: px(10), style: "italic", plain(line.notes)))
  }
  if line.lot_code != none or line.due_date != none {
    let parts = ()
    if line.lot_code != none { parts.push(labels.lot + " " + line.lot_code) }
    if line.due_date != none { parts.push(labels.expires + " " + line.due_date) }
    par(text(size: px(8), style: "italic", parts.join(" | ")))
  }
}

#let line-cells(line, number, labels, with-orders, usd) = {
  let quantity = dec(line.quantity)
  let charge = line.allowance_charges.at(0, default: none)
  let tax = line.taxes.at(0, default: none)
  let tax-amount = if tax != none { dec(tax.tax_amount) } else { decimal("0") }
  let discount = if charge != none { dec(charge.amount) } else { decimal("0") }
  let converted(value) = if usd != none { (usd-cell(value, usd),) } else { () }
  if line.description in aiu {
    let gross = quantity * dec(line.price_amount)
    (
      str(number), line.code, plain(line.description), "", "", number-format(line.price_amount), ..converted(dec(line.price_amount)),
      number-format(tax-amount), ..converted(tax-amount),
      number-format(discount), ..converted(discount),
      discount-percent(line), number-format(gross), ..converted(gross),
    )
  } else {
    let unit = dec(line.line_extension_amount) / quantity
    (
      str(number), line.code, description-cell(line, labels), ..if with-orders { (plain(line.purchase_order_number),) },
      number-format(quantity), line.unit_measure, number-format(unit), ..converted(unit),
      if tax != none { number-format(tax-amount / quantity) } else { "E" },
      ..if usd == none { () } else if tax != none { converted(tax-amount / quantity) } else { (table.cell(fill: rgb(194, 241, 194), "E"),) },
      number-format(discount), ..converted(discount),
      discount-percent(line), number-format(line.line_extension_amount), ..converted(dec(line.line_extension_amount)),
    )
  }
}

#let totals-rows(document, labels, usd) = {
  let figures = amounts(document)
  let totals = document.totals
  let money(label, value) = (label, number-format(value), ..if usd != none { (number-format(dec(value) / usd),) })
  let rows = (
    (labels.lines, str(document.lines.len()), ..if usd != none { (str(document.lines.len()),) }),
    money(labels.base-total, totals.line_extension_amount),
    money(labels.taxes-total, figures.taxes),
    money(labels.withholdings-total, figures.withholdings),
    money(labels.line-discounts, figures.line-discounts),
    money(labels.global-discounts, figures.allowances),
  )
  if totals.charge_total_amount != none and dec(totals.charge_total_amount) > 0 {
    for (index, charge) in document.allowance_charges.filter(charge => charge.charge_indicator).enumerate() {
      rows.push(money(if charge.reason != none { charge.reason } else { labels.global-charge + str(index + 1) }, charge.amount))
    }
  }
  if figures.balance > 0 {
    rows.push(money(labels.balance, figures.balance))
  }
  rows + (money(labels.net, figures.due), money(labels.payable, figures.due))
}

#let classic(view, labels, words, foreign-words) = {
  let document = view.document
  let style = sheet(view)
  let export = document.export
  let usd = if export != none { dec(export.exchange_rate) } else { none }
  let with-orders = document.lines.any(line => line.purchase_order_number not in (none, ""))
  let usd-header(label) = if usd != none { (nowrap(label + " USD"),) } else { () }
  hide(par(labels.invoice + " " + labels.number + document.prefix + " - " + document.number))
  rule()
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
    if document.health.print_users {
      health-tables(document, labels, style, health-keys, health-widths, health-keys)
    }
    empty-line(px(10), factor: 1)
  }
  sheet-table(
    style,
    columns: 10 + int(with-orders) + if usd != none { 4 } else { 0 },
    header: (
      "#", labels.code, labels.description, ..if with-orders { (nowrap(labels.purchase-order),) },
      labels.quantity, "UM", nowrap(labels.unit-value), ..usd-header(labels.unit-value),
      labels.tax, ..usd-header(labels.tax),
      labels.discount, ..usd-header(labels.discount),
      "%", nowrap(labels.item-value), ..usd-header(labels.item-value),
    ),
    aligns: (left, left, left) + (right,) * 12,
    rows: document.lines.enumerate().map(((index, line)) => line-cells(line, index + 1, labels, with-orders, usd)),
  )
  empty-line(px(10), factor: 1)
  summary-tables(style, (labels.taxes, labels.withholdings, labels.totals), (40, 30, 30), (
    tax-section(document.taxes, labels, usd),
    tax-section(document.withholdings, labels, usd),
    (header: (labels.concept, labels.value, ..usd-header(labels.value)), aligns: (left, right, right), rows: totals-rows(document, labels, usd)),
  ))
  v(px(10) - px(25) + 2 * 1.12 * 12pt)
  align(right, par(labels.words + ": " + if usd != none { foreign-words } else { words } + labels.words-suffix))
  if document.bank_accounts.len() > 0 {
    bank-accounts(document, labels, style)
  }
  if document.notes != none {
    notes-box(document, labels)
  }
  block(above: px(20), height: px(120), width: 100%, if document.payment_confirmation {
    par(text(style: "italic", (labels.report)(document.issuer.company.phone, document.issuer.company.email)))
    par(labels.signature)
    par(labels.signer)
    par(labels.signed)
  })
  signature-image()
}

#let body(view) = classic(view, spanish, view.words.due, view.words.due_in_foreign_currency)
