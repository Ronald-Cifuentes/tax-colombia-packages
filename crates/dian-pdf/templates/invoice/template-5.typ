#import "/mpdf.typ": *
#import "/invoice/parts.typ": *

#let pairs-width(rows, share) = {
  let widest(cells) = calc.max(0pt, ..cells.map(cell => measure(text(size: px(9), cell)).width))
  calc.max(widest(rows.map(row => row.first())) / share, widest(rows.map(row => row.last())) / (1 - share))
}

#let pairs-table(rows, share, width) = {
  set text(..line-box(1.2))
  grid(columns: (share * width, (1 - share) * width), align: left + horizon, ..rows.flatten())
}

#let information(document, labels, medium) = layout(region => {
  let party = document.counterparty
  let forms = document.payment_forms
  let first = first-form(document)
  let order = document.order_reference
  let methods = (labels.payment-methods, forms.map(form => [#form.method]).join(linebreak()))
  let export = document.export
  set text(size: px(9))
  let columns = (
    (
      rows: (
        (labels.customer, plain(party.name)),
        (labels.identification, party.identification_number + "-" + plain(party.dv)),
        (labels.regime, party.regime),
        (labels.obligation, party.liabilities),
        (labels.email, plain(party.email)),
        ..if forms.len() > 0 { ((labels.payment-form, first.form), ..if medium { (methods,) }) },
      ),
      share: 0.4,
      inset: (left: px(4), right: px(4), y: px(2)),
    ),
    (
      rows: (
        (labels.address, plain(party.address)),
        (labels.city, city(party)),
        (labels.telephone, plain(party.phone)),
        ..if forms.len() > 0 { (methods,) },
      ),
      share: 0.5,
      inset: (left: px(9), right: px(4), y: px(2)),
    ),
    (
      rows: (
        ..if order != none and order.id != none { ((labels.order-number, order.id),) },
        ..if order != none and order.issue_date != none { ((labels.order-date, order.issue_date),) },
        ..health-period-rows(document, labels),
        ..if document.account_number != none { ((labels.account, document.account_number),) },
        ..if export != none { export-rows(export, labels) },
        ..if forms.len() > 0 { ((labels.term, plain(first.duration_measure) + labels.days), (labels.due-date, plain(first.due_date))) },
        ..if document.seller_name != none { ((labels.seller, document.seller_name),) },
      ),
      share: 0.5,
      inset: (left: px(4), right: px(4), y: px(2)),
    ),
  )
  let naturals = columns.map(column => pairs-width(column.rows, column.share))
  let total = calc.min(region.width, columns.zip(naturals).map(((column, natural)) => natural + column.inset.left + column.inset.right).sum())
  let widths = (45 / 105 * total, 35 / 105 * total, region.width - 80 / 105 * total)
  grid(
    columns: widths,
    ..columns.zip(naturals, widths).enumerate().map(((index, (column, natural, width))) => grid.cell(
      inset: column.inset,
      align: if index == 2 { right } else { left },
      pairs-table(column.rows, column.share, calc.min(natural, width - column.inset.left - column.inset.right)),
    )),
  )
})

#let description-cell(line, labels, medium) = {
  if medium {
    text(size: px(10), par(plain(line.description)))
    if line.notes != none {
      text(size: px(7), style: "italic", par(plain(line.notes)))
    }
  } else {
    par(plain(line.description))
    if line.notes != none {
      text(size: px(6), style: "italic", par(plain(line.notes)))
    }
    if line.lot_code != none or line.due_date != none {
      let parts = ()
      if line.lot_code != none { parts.push(labels.lot + " " + line.lot_code) }
      if line.due_date != none { parts.push(labels.expires + " " + line.due_date) }
      text(size: px(6), style: "italic", par(parts.join(" | ")))
    }
  }
}

#let line-cells(line, number, with-orders, describe) = {
  let quantity = dec(line.quantity)
  let charge = line.allowance_charges.at(0, default: none)
  let tax = line.taxes.at(0, default: none)
  let discount = if charge != none { dec(charge.amount) } else { decimal("0") }
  let extension = dec(line.line_extension_amount)
  if line.description in aiu {
    (
      str(number), line.code, describe(line, true),
      "", "", number-format(line.price_amount), number-format(if tax != none { tax.tax_amount } else { 0 }),
      number-format(discount), if charge != none { discount-percent(line, guarded: false) } else { "0.00" },
      number-format(quantity * dec(line.price_amount)),
    )
  } else {
    (
      str(number), line.code, describe(line, false), ..if with-orders { (plain(line.purchase_order_number),) },
      number-format(quantity), line.unit_measure, number-format((extension + discount) / quantity),
      if tax != none { number-format(dec(tax.tax_amount) / quantity) } else { "E" },
      ..if charge != none {
        (number-format(discount / quantity), discount-percent(line, guarded: false), number-format(if tax != none { extension + dec(tax.tax_amount) } else { extension }))
      } else {
        ("0.00", "0.00", number-format(quantity * (extension / quantity)))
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
    (labels.line-discounts, number-format(document.lines.filter(line => line.allowance_charges.len() > 0).map(line => dec(line.allowance_charges.first().amount) / dec(line.quantity)).sum(default: decimal("0")))),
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
  rows + ((labels.net, number-format(figures.due)), (labels.payable, number-format(figures.due)))
}

#let banded(view, color, medium) = {
  let document = view.document
  let labels = spanish
  let style = sheet(view)
  let banded-style = style + (thead: color)
  let resolution = document.resolution
  let with-orders = document.lines.any(line => line.purchase_order_number not in (none, ""))
  v(0.83 * px(10))
  block(width: 100%, height: px(3), fill: rule-gray)
  v(0.83 * px(10))
  if document.head_note != none {
    sheet-table(style, columns: 1, header: (plain(document.head_note),), rows: ())
  }
  information(document, labels, medium)
  empty-line(px(10), factor: 1)
  if document.health != none {
    if document.health.print_users {
      health-tables(document, labels, style, health-keys, health-widths, health-keys)
    }
    empty-line(px(10), factor: 1)
  }
  sheet-table(
    banded-style,
    columns: 10 + int(with-orders),
    header: ("#", labels.code, labels.description, ..if with-orders { (nowrap(labels.purchase-order),) }, labels.quantity, "UM", nowrap(labels.unit-value), labels.tax, labels.discount, "%", nowrap(labels.item-value)),
    aligns: (left, left, left) + (right,) * 8,
    rows: document.lines.enumerate().map(((index, line)) => line-cells(line, index + 1, with-orders, (line, aiu) => if not aiu { description-cell(line, labels, medium) } else if medium { text(size: px(10), plain(line.description)) } else { plain(line.description) })),
  )
  empty-line(px(10), factor: 1)
  summary-tables(
    style,
    (table.cell(stroke: none, ""), "Impuestos y Retenciones", labels.totals),
    (30, 35, 35),
    (
      align(center, {
        text(size: px(7), weight: "bold", par(("Resolución de Facturación Electrónica", "Nro. " + resolution.number + " de " + resolution.date, "Prefijo: " + resolution.prefix + ", Rango " + resolution.from + " Al " + resolution.to, "Vigencia Desde: " + resolution.valid_from + " Hasta: " + resolution.valid_to).join(linebreak())))
        qr-image(px(180))
      }),
      (header: (labels.type, labels.base, labels.percent, labels.value), aligns: (left, right, right, right), rows: tax-section(document.taxes + document.withholdings, labels, none).rows),
      (header: (labels.concept, labels.value), aligns: (left, right), rows: totals-rows(document, labels)),
    ),
    section-style: banded-style,
  )
  v(-px(25) + 2 * 1.12 * 12pt + 1.12 * px(10))
  par("PRECIO EN LETRAS SON: " + view.words.due + labels.words-suffix)
  if document.notes != none {
    v(1.12 * px(10))
    css-box({
      v(1.12 * px(10))
      par("OBSERVACIONES:")
      v(1.12 * px(10))
      text(size: px(9), style: "italic", par(plain(document.notes)))
      v(1.12 * px(9))
    })
  }
  block(above: px(20), height: px(120), width: 100%, if document.payment_confirmation {
    par(text(style: "italic", (labels.report)(document.issuer.company.phone, document.issuer.company.email)))
    par(labels.signature)
    par(labels.signer)
    par(labels.signed)
  })
  signature-image()
}

#let body(view) = banded(view, rgb(103, 237, 88), true)
