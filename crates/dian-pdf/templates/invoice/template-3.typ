#import "/mpdf.typ": *
#import "/invoice/parts.typ": *
#import "/invoice/template-5.typ": line-cells

#let receipt-labels = spanish + (
  heading: "FACTURA ELECTRONICA DE VENTA ",
  issuer-address: " - Dirección: ",
  issuer-phone: "Tel: ",
  issuer-mail: " - Correo: ",
  issued-validated: " - Fecha Validación DIAN: ",
  resolution-number: "Resolución de Facturación Electrónica No. ",
  range-prefix: "Prefijo: ",
  range-lower: " al ",
  validity: "Vigencia Desde: ",
  telephone-line: "Teléfono: ",
  quantity: "Cant.",
  vat: "IVA",
  lines: "Nro Lineas",
  base-total: "Base",
  taxes-total: "Impuestos",
  withholdings-total: "Retenciones",
  discounts: "Descuentos",
  balance: "Saldo Anterior",
  footer-number: "Factura No: ",
  footer-generated: "Fecha y Hora de Generación: ",
  thanks: "GRACIAS POR SU COMPRA",
  health: spanish.health + (contract: "Info. Contrat.", modality: "Modalidad Contratacion: ", contract-number: "Nro Contrato: "),
)

#let company-rows(document, labels) = {
  let issuer = document.issuer
  let company = issuer.company
  let establishment = issuer.establishment
  let resolution = document.resolution
  let zone = issuer.special_economic_zone
  let place = if establishment.municipality != none { (establishment.municipality, establishment.department) } else { (company.municipality, company.department) }
  (
    (
      plain(company.name),
      ..if establishment.name not in (none, "Oficina Principal") { (plain(establishment.name),) },
      "NIT: " + company.identification_number + "-" + plain(company.dv) + labels.issuer-address + plain(company.address),
      labels.issuer-phone + plain(company.phone) + labels.issuer-mail + plain(company.email),
    ),
    (
      labels.heading + document.prefix + " - " + document.number,
      labels.issued + document.date + labels.issued-validated + document.date,
      labels.validation-time + document.time,
    ),
    (
      ..if issuer.vat_responsibility not in (none, company.regime) { (company.regime + " - " + issuer.vat_responsibility,) },
      ..if issuer.identification_type != none { (labels.identification-type + issuer.identification_type,) },
      ..if issuer.ica_rate not in (none, "100") { (labels.ica + issuer.ica_rate + "‰",) },
      ..if issuer.economic_activity != none { (labels.activity + issuer.economic_activity,) },
      ..if zone != none { (labels.zone-year + zone-years(zone).first() + labels.zone-society + zone-years(zone).last(),) },
      labels.resolution-number + resolution.number + " de " + resolution.date,
      labels.range-prefix + resolution.prefix + labels.range + resolution.from + labels.range-lower + resolution.to,
      labels.validity + resolution.valid_from + labels.valid-to + resolution.valid_to,
      ..if zone != none { (labels.zone-warning,) },
    ),
    (
      (if establishment.address != none { establishment.address } else { company.address }, place.first(), place.last(), company.country).map(plain).join(" - "),
      labels.telephone-line + plain(if establishment.phone != none { establishment.phone } else { company.phone }),
      labels.mail + issuer-email(issuer),
    ),
  )
}

#let party-rows(document, labels, size) = {
  let party = document.counterparty
  let forms = document.payment_forms
  let first = first-form(document)
  let order = document.order_reference
  let export = document.export
  let pair(label, ..values) = (slot(piece(label, size)), slot(..values.pos().map(value => piece(value, size))))
  (
    (
      pair(labels.identification, party.identification_number + "-" + plain(party.dv)),
      pair(labels.customer, party.name),
      pair(labels.regime, party.regime),
      pair(labels.obligation, party.liabilities),
      pair(labels.address, party.address),
      pair(labels.city, city(party)),
      pair(labels.telephone, party.phone),
      pair(labels.email, party.email),
    ),
    (
      ..if forms.len() > 0 {
        (
          pair(labels.payment-form, first.form),
          pair(labels.payment-methods, ..forms.map(form => form.method)),
          pair(labels.term, plain(first.duration_measure) + labels.days),
          pair(labels.due-date, first.due_date),
        )
      },
      ..if document.seller_name != none { (pair(labels.seller, document.seller_name),) },
      ..if order != none and order.id != none { (pair(labels.order-number, order.id),) },
      ..if order != none and order.issue_date != none { (pair(labels.order-date, order.issue_date),) },
      ..health-period-rows(document, labels).map(((label, value)) => pair(label, value)),
      ..if document.account_number != none { (pair(labels.account, document.account_number),) },
      ..if export != none { export-rows(export, labels).map(((label, value)) => pair(label, value)) },
    ),
  )
}

#let party-table(document, labels, available) = context {
  let size = px(12)
  let padding = (x: px(4), y: px(2))
  let insets = ((left: px(4), right: px(4)), (left: px(12), right: px(4)))
  let sides = party-rows(document, labels, size)
  let extents = sides.map(rows => table-extents(rows, 2, padding))
  let outer = extents.zip(insets).map((((maximums, minimums), inset)) => (maximums.sum() + inset.left + inset.right, minimums.sum() + inset.left + inset.right))
  let fit = fitted-widths((outer.map(pair => pair.first()), outer.map(pair => pair.last())), (0.6, 0.4), available)
  let body = {
    set text(size: size)
    grid(
      columns: fit.widths,
      ..sides.zip(insets, fit.widths).map(((rows, inset, width)) => grid.cell(
        inset: (left: inset.left, right: inset.right, y: px(2)),
        fitted-table(rows, (none, none), width - inset.left - inset.right),
      )),
    )
  }
  if fit.factor > 1 { shrink(fit.factor, body) } else { body }
}

#let item-rows(document, labels, size) = {
  let with-orders = document.lines.any(line => line.purchase_order_number not in (none, ""))
  let header = ("#", labels.code, labels.description, ..if with-orders { (labels.purchase-order,) }, labels.quantity, "UM", labels.unit-value, labels.tax, labels.discount, "%", labels.item-value)
  let describe(line, aiu) = slot(
    piece(line.description, size),
    ..if not aiu and line.notes != none { (piece(line.notes, 0.9 * size, style: "italic"),) },
    ..if not aiu and (line.lot_code != none or line.due_date != none) {
      (piece(((labels.lot, line.lot_code), (labels.expires, line.due_date)).filter(((label, value)) => value != none).map(((label, value)) => label + " " + value).join(" | "), 0.6 * size, style: "italic"),)
    },
  )
  (
    header.map(title => slot(piece(title, size, weight: "bold"))),
    ..document.lines.enumerate().map(((index, line)) => {
      let aiu-line = line.description in aiu
      line-cells(line, index + 1, with-orders, describe).enumerate().map(((column, cell)) => if type(cell) == dictionary { cell } else {
        slot(piece(cell, size), align: if column > 2 + int(with-orders) or (aiu-line and column == 1) { right } else { left })
      })
    }),
  )
}

#let totals-rows(document, labels, size) = {
  let figures = amounts(document)
  let entry(label, value, weight: "bold", align: left) = (slot(piece(label, size, weight: weight)), slot(piece(value, size), align: align))
  (
    entry(labels.lines, str(document.lines.len())),
    entry(labels.base-total, number-format(document.totals.line_extension_amount)),
    entry(labels.taxes-total, number-format(figures.taxes)),
    entry(labels.withholdings-total, number-format(figures.withholdings)),
    ..if document.totals.allowance_total_amount != none { (entry(labels.discounts, number-format(figures.allowances)),) },
    ..if figures.balance > 0 { (entry(labels.balance, number-format(figures.balance)),) },
    entry(labels.net, number-format(figures.due), align: right),
    entry(labels.payable, number-format(figures.due), align: right),
  )
}

#let body(view) = {
  let document = view.document
  let page = view.layout.page
  let available = (page.width - page.left - page.right) * 1mm
  let labels = receipt-labels
  set text(size: px(10))
  {
    set text(size: px(8), ..line-box(1.2))
    let row(lines) = block(width: 100%, inset: (x: px(4), y: px(2)), align(center, lines.map(par).join()))
    block(width: 100%, inset: (x: px(4), y: px(2)), {
      let logo = sys.inputs.at("logo", default: none)
      image-line(align(center, if logo != none { natural-image(logo, px(170), page.height * 1mm) } else { box(width: px(14), height: px(16)) }))
      v(px(5))
    })
    for lines in company-rows(document, labels) {
      row(lines)
    }
  }
  rule()
  party-table(document, labels, available)
  rule()
  if document.health != none {
    health-tables(document, labels, shared-sheet, ("provider", "contract", "payments"), (12, 29, 18), ("provider", "contract", "payments"))
    empty-line(px(10), factor: 1)
  }
  fitted-table(item-rows(document, labels, px(50)), (none,) * (10 + int(document.lines.any(line => line.purchase_order_number not in (none, "")))), available, heading: 1)
  tax-summary(document, (labels.vat, labels.withholdings), px(10), "regular", available)
  v(px(8))
  fitted-table(totals-rows(document, labels, px(10)), (none, none), available)
  v(-px(25) + 2 * 1.12 * 12pt)
  align(right, par(labels.words + ": " + view.words.due + labels.words-suffix))
  if document.notes != none {
    notes-box(document, labels)
  } else {
    v(1.12 * px(10))
  }
  v(px(10))
  {
    set text(size: px(8))
    rule(below: px(4))
    v(px(3))
    {
      set text(size: 0.65 * px(8), ..line-box(1.4))
      align(center, {
        par(labels.footer-number + document.prefix + " - " + document.number)
        par(labels.footer-generated + document.date + " - " + document.time)
        par("CUFE: " + document.unique_code)
      })
      v(1.12 * 0.65 * px(8))
    }
    image-line(align(center, qr-image(70%)))
    if document.foot_note != none {
      v(px(3))
      text(size: 0.65 * px(8), ..line-box(1.4), align(center, par(plain(document.foot_note))))
    }
    v(0.83 * 1.17 * px(8))
    text(size: 1.17 * px(8), weight: "bold", align(center, par(labels.thanks)))
  }
}
