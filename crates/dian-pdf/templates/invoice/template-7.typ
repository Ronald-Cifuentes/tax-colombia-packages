#import "/mpdf.typ": *
#import "/invoice/parts.typ": *

#let receipt-labels = (
  identification: "NIT: ",
  address: "Dirección: ",
  phone: "Tel: ",
  mail: "Correo: ",
  heading: "FACTURA ELECTRÓNICA DE VENTA",
  issued: "Fecha Emisión: ",
  time: "Hora: ",
  resolution: "Resolución DIAN: ",
  prefix: "Prefijo: ",
  range: ", Rango ",
  range-to: " al ",
  validity: "Vigencia: ",
  validity-to: " a ",
  document-type: "Tipo Doc: ",
  ica: "ICA: ",
  activity: "Act. Econ.: ",
  customer: "Cliente:",
  customer-identification: "NIT/CC:",
  customer-place: "Dir./Ciudad:",
  customer-contact: "Tel/Email:",
  customer-regime: "Rég/Obl.:",
  order-number: "Número Pedido:",
  order-date: "Fecha Pedido:",
  delivery-terms: "Terminos de Entrega:",
  exchange-rate: "T.R.M:",
  exchange-date: "Fecha T.R.M:",
  currency: "Tipo Moneda:",
  code: "Código",
  quantity: "Cantidad",
  unit: "UM",
  description: "Descripción",
  unit-value: "Val. Unit",
  item-value: "Val. Item",
  lot: "Lote:",
  expires: "Vence:",
  vat: "IVA",
  withholdings: "Retenciones",
  subtotal: "SUBTOTAL:",
  taxes: "IMPUESTOS:",
  discounts: "DESCUENTOS:",
  withholdings-total: "RETENCIONES:",
  balance: "Saldo Anterior:",
  payable: "TOTAL A PAGAR:",
  words: "SON:",
  words-suffix: " M/CTE",
  payment-form: "Forma de Pago:",
  payment-methods: "Medios:",
  term: "Plazo:",
  days: " días",
  due-date: "Vence:",
  code-title: "CUFE:",
  thanks: "GRACIAS POR SU COMPRA",
  health: spanish.health + (title: "INFORMACIÓN REFERENCIAL SECTOR SALUD", contract: "Info. Contratación", contract-number: "Nro Contrato: ", moderating-fee: "Cuota Moderadora: "),
)

#let receipt-sheets = (
  shared: (body: px(10), line: 1, desc: px(10), son: px(10), strong: "regular", bold: "regular", color: none, full: false, valign: horizon, heading-fill: none, heading-rule: none, rule-gap: 0.83 * px(10), table-gap: 0pt),
  own: (body: px(13), line: 1.33, desc: px(10), son: px(9), strong: "bold", bold: "bold", color: rgb("#222222"), full: true, valign: top, heading-fill: rgb("#f8f8f8"), heading-rule: 0.75pt + rgb("#333333"), rule-gap: px(8), table-gap: px(2)),
)

#let issuer-lines(document, labels) = {
  let issuer = document.issuer
  let company = issuer.company
  let establishment = issuer.establishment
  let municipality = if establishment.municipality != none { (establishment.municipality, establishment.department) } else { (company.municipality, company.department) }
  (
    labels.identification + company.identification_number + if company.dv != none { "-" + company.dv } else { "" },
    labels.address + plain(if establishment.address != none { establishment.address } else { company.address }),
    (municipality.first(), municipality.last(), company.country).map(plain).join(" - "),
    labels.phone + plain(if establishment.phone != none { establishment.phone } else { company.phone }),
    labels.mail + issuer-email(issuer),
  )
}

#let regime-notes(document, labels) = {
  let issuer = document.issuer
  let company = issuer.company
  (
    ..if issuer.vat_responsibility not in (none, company.regime) { (company.regime + " - " + issuer.vat_responsibility,) },
    ..if issuer.identification_type != none { (labels.document-type + issuer.identification_type,) },
    ..if issuer.ica_rate not in (none, "100") { (labels.ica + issuer.ica_rate + "‰",) },
    ..if issuer.economic_activity != none { (labels.activity + issuer.economic_activity,) },
  ).join(" | ")
}

#let party-rows(document, labels, size) = {
  let party = document.counterparty
  let pair(label, value) = (slot(piece(label, size)), slot(piece(value, size)))
  (
    pair(labels.customer, party.name),
    pair(labels.customer-identification, party.identification_number + if party.dv != none { "-" + party.dv } else { "" }),
    pair(labels.customer-place, plain(party.address) + " - " + city(party)),
    pair(labels.customer-contact, plain(party.phone) + if party.email not in (none, "") { " / " + party.email } else { "" }),
    ..if party.regime != none or party.liabilities != none { (pair(labels.customer-regime, (party.regime, party.liabilities).filter(value => value != none).join(" / ")),) },
  )
}

#let item-rows(document, labels, size) = {
  let bold(title, align) = slot(piece(title, size, weight: "bold"), align: align)
  (
    (bold(labels.code, left), bold(labels.quantity, center), bold(labels.unit, center), bold(labels.description, left), bold(labels.unit-value, right), bold(labels.item-value, right)),
    ..document.lines.map(line => {
      let quantity = dec(line.quantity)
      let extension = dec(line.line_extension_amount)
      let tax = line.taxes.at(0, default: none)
      let gross = if tax != none { extension + dec(tax.tax_amount) } else { extension }
      let aiu-line = line.description in aiu
      (
        slot(piece(line.code, size)),
        slot(piece(if aiu-line { "" } else { number-format(quantity) }, size), align: center),
        slot(piece(if aiu-line { "" } else { line.unit_measure }, size), align: center),
        slot(
          piece(line.description, size),
          ..if not aiu-line and line.notes != none { (piece(line.notes, size, style: "italic"),) },
          ..if not aiu-line and (line.lot_code != none or line.due_date != none) {
            (piece(((labels.lot, line.lot_code), (labels.expires, line.due_date)).filter(((label, value)) => value != none).map(((label, value)) => label + " " + value).join(" | "), px(7), style: "italic"),)
          },
        ),
        slot(piece(if aiu-line { number-format(line.price_amount) } else { number-format(gross / if quantity > 0 { quantity } else { 1 }) }, size, spaced: not aiu-line), align: right),
        slot(piece(if aiu-line { number-format(quantity * dec(line.price_amount)) } else { number-format(gross) }, size), align: right),
      )
    }),
  )
}

#let totals-rows(document, labels, size, weight) = {
  let figures = amounts(document)
  let entry(label, value) = (slot(piece(label, size, weight: weight), align: right), slot(piece(value, size, weight: weight), align: right))
  (
    entry(labels.subtotal, number-format(document.totals.line_extension_amount)),
    entry(labels.taxes, number-format(figures.taxes)),
    ..if document.totals.allowance_total_amount != none { (entry(labels.discounts, number-format(figures.allowances)),) },
    ..if document.withholdings.len() > 0 { (entry(labels.withholdings-total, number-format(figures.withholdings)),) },
    ..if figures.balance > 0 { (entry(labels.balance, number-format(figures.balance)),) },
    entry(labels.payable, number-format(figures.due)),
  )
}

#let labelled(label, value, weight) = par({
  text(weight: weight, label)
  " " + value
})

#let health-receipt(document, labels, style, available) = {
  let keys = ("provider", "contract", "payments")
  let users = document.health.users.map(user => health-columns(user, labels))
  if style.full {
    let size = style.desc
    let titles = keys.map(key => slot(piece(labels.health.at(key), size, weight: "bold"), align: center))
    fitted-table(
      (
        (slot(piece(labels.health.title, size, weight: "bold"), align: center, span: 3),),
        titles,
        ..users.map(columns => keys.map(key => slot(..columns.at(key).map(line => piece(line, size)), align: if key == "provider" { center } else { left }))),
      ),
      (none,) * 3,
      available,
      full: true,
      valign: style.valign,
      heading: 2,
      heading-fill: style.heading-fill,
    )
  } else {
    sheet-table(
      shared-sheet,
      columns: 3,
      header: (table.cell(colspan: 3, strong(labels.health.title)), ..keys.map(key => labels.health.at(key))),
      header-rows: 2,
      aligns: (center, left, left),
      rows: users.map(columns => keys.map(key => columns.at(key).map(par).join())),
    )
  }
  v(px(4))
  set text(size: style.desc)
  labelled(labels.health.start, plain(document.health.period_start_date), style.strong)
  labelled(labels.health.end, plain(document.health.period_end_date), style.strong)
  v(px(4))
}

#let body(view) = {
  let document = view.document
  let resolution = document.resolution
  let page = view.layout.page
  let available = (page.width - page.left - page.right) * 1mm
  let labels = receipt-labels
  let style = if view.layout.stylesheet == 7 { receipt-sheets.own } else { receipt-sheets.shared }
  let forms = document.payment_forms
  let order = document.order_reference
  let export = document.export
  let divider = rule(above: style.rule-gap, below: style.rule-gap)
  set text(size: style.body, ..line-box(style.line))
  set text(fill: style.color) if style.color != none
  let logo = sys.inputs.at("logo", default: none)
  if logo != none {
    image-line(align(center, box(width: px(170), height: px(80), align(center + horizon, natural-image(logo, px(170), px(80))))))
    v(px(5))
  }
  align(center, text(size: px(13), weight: style.bold, {
    par(plain(document.issuer.company.name))
    if document.issuer.establishment.name not in (none, "Oficina Principal") {
      par(plain(document.issuer.establishment.name))
    }
  }))
  align(center, text(size: style.desc, ..line-box(1.2), issuer-lines(document, labels).map(par).join()))
  divider
  align(center, text(size: px(12), weight: style.bold, par(labels.heading) + par(document.prefix + " - " + document.number)))
  align(center, text(size: style.desc, par(labels.issued + document.date) + par(labels.time + document.time)))
  v(px(2))
  align(center, text(size: style.desc, {
    par(labels.resolution + resolution.number + " de " + resolution.date)
    par(labels.prefix + resolution.prefix + labels.range + resolution.from + labels.range-to + resolution.to)
    par(labels.validity + resolution.valid_from + labels.validity-to + resolution.valid_to)
  }))
  divider
  let notes = regime-notes(document, labels)
  if notes != "" {
    align(center, text(size: style.desc, ..line-box(1.1), par(notes)))
  }
  v(px(2))
  {
    set text(size: style.desc)
    fitted-table(party-rows(document, labels, style.desc), (0.32, none), available, padding: (x: px(2), y: px(1)), full: style.full, valign: style.valign)
  }
  v(px(2))
  {
    set text(size: style.desc)
    if order != none and order.id != none { labelled(labels.order-number, order.id, style.strong) }
    if order != none and order.issue_date != none { labelled(labels.order-date, order.issue_date, style.strong) }
    if export != none {
      labelled(labels.delivery-terms, plain(export.loss_risk_responsibility_code) + " - " + plain(export.loss_risk), style.strong)
      labelled(labels.exchange-rate, number-format(export.calculation_rate), style.strong)
      labelled(labels.exchange-date, plain(export.calculation_rate_date), style.strong)
      labelled(labels.currency, plain(export.currency), style.strong)
    }
  }
  divider
  if document.health != none {
    health-receipt(document, labels, style, available)
    divider
  }
  fitted-table(item-rows(document, labels, style.desc), (none,) * 6, available, full: style.full, valign: style.valign, heading: 1, heading-fill: style.heading-fill, heading-rule: style.heading-rule)
  v(calc.max(style.table-gap, px(8)))
  tax-summary(document, (labels.vat, labels.withholdings), px(10), style.strong, available, full: true, valign: style.valign)
  v(style.table-gap)
  fitted-table(totals-rows(document, labels, style.desc, style.bold), (none, none), available, full: style.full, valign: style.valign)
  v(style.table-gap)
  divider
  align(center, text(size: style.son, {
    text(weight: style.strong, labels.words)
    " " + view.words.due + labels.words-suffix
  }))
  divider
  if forms.len() > 0 {
    let first = first-form(document)
    set text(size: style.desc)
    labelled(labels.payment-form, first.form, style.strong)
    labelled(labels.payment-methods, forms.map(form => form.method).join(", "), style.strong)
    labelled(labels.term, plain(first.duration_measure) + labels.days, style.strong)
    labelled(labels.due-date, plain(first.due_date), style.strong)
  }
  v(px(5))
  context {
    let size = px(6)
    let title = measure(text(size: size, weight: style.strong, labels.code-title + " ")).width
    align(center, text(size: size, if title + measure(text(size: size, document.unique_code)).width <= available {
      par(text(weight: style.strong, labels.code-title) + " " + document.unique_code)
    } else {
      par(text(weight: style.strong, labels.code-title))
      broken-lines(document.unique_code, available, size).map(par).join()
    }))
  }
  image-line(align(center, qr-image(50%)))
  v(px(5))
  if document.notes != none {
    align(center, text(size: style.desc, style: "italic", par(plain(document.notes))))
  }
  if document.foot_note != none {
    align(center, text(size: px(6), par(plain(document.foot_note))))
  }
  v(1.12 * style.desc)
  block(width: 100%, breakable: false, {
    align(center, text(size: style.desc, weight: "bold", par(labels.thanks)))
    v(1.12 * style.desc)
  })
}
