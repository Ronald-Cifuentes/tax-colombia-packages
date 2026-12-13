#import "/mpdf.typ": *
#import "/invoice/parts.typ": city, first-form, natural-image, qr-image, sum-of

#let titles = (
  point-of-sale: "DOCUMENTO EQUIVALENTE ELECTRÓNICO TIQUETE DE MÁQUINA REGISTRADORA CON SISTEMA P.O.S.",
  equivalent-credit-note: "NOTA DE AJUSTE DE TIPO CRÉDITO AL DOCUMENTO EQUIVALENTE",
  equivalent-debit-note: "NOTA DE AJUSTE DE TIPO DEBITO AL DOCUMENTO EQUIVALENTE",
)
#let ink = rgb("#222222")
#let header-fill = rgb("#f8f8f8")
#let header-rule = px(1) + rgb("#333333")

#let dashed() = block(
  above: px(8),
  below: px(8),
  line(length: 100%, stroke: (paint: rgb("#bbbbbb"), thickness: px(1), dash: "dashed")),
)

#let centered(size: px(10), weight: "regular", lines) = align(center, {
  set text(size: size, weight: weight, ..line-box(1.2))
  for line in lines.filter(line => line != none) {
    par(line)
  }
})

#let pairs(rows) = {
  set text(size: px(10), ..line-box(1.2))
  grid(
    columns: (32%, 1fr),
    inset: (x: px(2), y: px(1)),
    ..rows.filter(((label, value)) => value != none and value != "").map(((label, value)) => (label, plain(value))).flatten(),
  )
}

#let breakable(value) = value.clusters().join("\u{200B}")

#let receipt-table(columns, aligns, header, rows) = {
  set text(size: px(10), ..line-box(1.2))
  table(
    columns: columns,
    inset: (x: px(4), y: px(2)),
    stroke: (x, y) => if y == 0 { (top: header-rule, bottom: header-rule) } else { none },
    fill: (x, y) => if y == 0 { header-fill },
    align: (x, y) => aligns.at(x) + top,
    table.header(..header.map(strong)),
    ..rows.flatten(),
  )
}

#let item-description(line) = {
  par(plain(line.description))
  if line.notes != none {
    par(text(style: "italic", plain(line.notes)))
  }
  for tax in line.taxes {
    par(text(size: px(8), style: "italic", tax.name + " " + if tax.percent != none { number-format(tax.percent) + "%" } else { number-format(tax.tax_amount) }))
  }
}

#let items-table(lines) = {
  set text(size: px(10), ..line-box(1.2))
  table(
    columns: (auto, 1fr, auto, auto),
    inset: (x: px(4), y: px(2)),
    stroke: (x, y) => if y == 0 { (top: header-rule) } else if y == 1 { (bottom: header-rule) } else { none },
    fill: (x, y) => if y < 2 { header-fill },
    align: (x, y) => if x < 2 { left + top } else { right + top },
    table.header(
      strong[Código], table.cell(colspan: 3, strong[Descripción]),
      strong[Cant.], strong[UM], strong[Val. Unit], strong[Val. Item],
    ),
    ..lines.map(line => {
      let quantity = dec(line.quantity)
      let total = dec(line.line_extension_amount) + line.taxes.map(tax => dec(tax.tax_amount)).sum(default: decimal("0"))
      (
        plain(line.code), table.cell(colspan: 3, item-description(line)),
        number-format(quantity), line.unit_measure, number-format(if quantity > 0 { total / quantity } else { total }), number-format(total),
      )
    }).flatten(),
  )
}

#let total-row(label, value) = (align(right, strong(label)), align(right, strong(number-format(value))))

#let body(view) = {
  let document = view.document
  let issuer = document.issuer
  let company = issuer.company
  let establishment = issuer.establishment
  let party = document.counterparty
  let resolution = document.resolution
  let sale = if document.point_of_sale != none { document.point_of_sale } else {
    (software_manufacturer: (:), cash_register: (:), buyer_benefits: (:))
  }
  let register = sale.cash_register
  let benefits = sale.buyer_benefits
  let manufacturer = sale.software_manufacturer
  let logo = sys.inputs.at("logo", default: none)
  let withholdings = sum-of(document.withholdings)
  let due = dec(document.totals.payable_amount) + dec(document.previous_balance) - withholdings
  set text(fill: ink)

  if logo != none {
    align(center, box(width: px(170), height: px(80), align(center + horizon, natural-image(logo, px(170), px(80)))))
    v(px(5))
  }
  centered(size: px(13), weight: "bold", (
    plain(company.name),
    if establishment.name != none and establishment.name != "Oficina Principal" { plain(establishment.name) },
  ))
  centered((
    "NIT: " + company.identification_number + if company.dv != none { "-" + company.dv } else { "" },
    company.regime + " - " + company.liabilities,
    "Dirección: " + plain(if establishment.address != none { establishment.address } else { company.address }),
    if establishment.municipality != none { establishment.municipality + " - " + establishment.department } else { company.municipality + " - " + company.department } + " - " + company.country,
    "Tel: " + plain(if establishment.phone != none { establishment.phone } else { company.phone }),
    "Correo: " + plain(if establishment.email != none { establishment.email } else { company.email }),
  ))
  dashed()
  centered(size: px(12), weight: "bold", (titles.at(document.kind), document.prefix + " - " + document.number))
  centered((
    "Fecha y hora de generación: " + document.date + " " + document.time,
    "Fecha y hora de expedición: " + document.date + " " + document.time,
  ))
  if resolution != none and document.kind == "point-of-sale" {
    v(px(2))
    centered((
      "Autorización DIAN No. " + resolution.number + " de " + resolution.date,
      "Prefijo: " + resolution.prefix + ", Rango " + resolution.from + " al " + resolution.to,
      "Vigencia: " + resolution.valid_from + " a " + resolution.valid_to,
    ))
  }
  let reference = document.billing_reference
  if reference != none {
    dashed()
    pairs((("Referencia:", reference.number), ("Fecha referencia:", reference.issue_date)))
    align(center, text(size: px(6), ..line-box(1.2), [*CUDE referencia:* #breakable(reference.unique_code)]))
  }
  let cash = (
    ("Caja:", register.at("plate_number", default: none)),
    ("Tipo de caja:", register.at("cash_type", default: none)),
    ("Ubicación:", register.at("location", default: none)),
    ("Cajero:", register.at("cashier", default: none)),
    ("Código de venta:", register.at("sales_code", default: none)),
  )
  if cash.any(((label, value)) => value not in (none, "")) {
    dashed()
    pairs(cash)
  }
  dashed()
  pairs((
    ("Cliente:", party.name),
    ("NIT/CC:", party.identification_number + if party.dv != none { "-" + party.dv } else { "" }),
    ("Dir./Ciudad:", if party.address != "" { party.address + " - " + city(party) }),
    ("Tel/Email:", (party.phone, party.email).filter(value => value != "").join(" / ", default: none)),
    ("Beneficios:", (benefits.at("code", default: none), benefits.at("name", default: none)).filter(value => value != none).join(" - ", default: none)),
    ("Puntos:", benefits.at("points", default: none)),
  ))
  dashed()
  items-table(document.lines)
  if document.taxes.len() > 0 {
    v(px(8))
    receipt-table(
      (1fr, auto, auto, auto),
      (left, right, right, right),
      ("Impuesto", "Tarifa", "Base", "Valor"),
      document.taxes.map(tax => (
        tax.name,
        if tax.percent != none { number-format(tax.percent) + "%" } else { number-format(tax.per_unit_amount) + " x " + number-format(tax.base_unit_measure) },
        number-format(tax.taxable_amount),
        number-format(tax.tax_amount),
      )),
    )
  }
  v(px(8))
  {
    set text(size: px(10), ..line-box(1.2))
    grid(
      columns: (1fr, auto),
      inset: (x: px(4), y: px(2)),
      ..total-row("SUBTOTAL:", document.totals.line_extension_amount),
      ..total-row("IMPUESTOS:", sum-of(document.taxes)),
      ..if document.totals.allowance_total_amount != none { total-row("DESCUENTOS:", document.totals.allowance_total_amount) },
      ..if document.withholdings.len() > 0 { total-row("RETENCIONES:", withholdings) },
      ..if dec(document.previous_balance) > 0 { total-row("Saldo Anterior:", document.previous_balance) },
      ..total-row("TOTAL A PAGAR:", due),
    )
  }
  dashed()
  centered(size: px(9), ([*SON:* #view.words.due M/CTE],))
  dashed()
  if document.payment_forms.len() > 0 {
    let form = first-form(document)
    pairs((
      ("Forma de pago:", form.form),
      ("Medio de pago:", document.payment_forms.map(form => form.method).join(", ")),
      ("Plazo:", if form.duration_measure != none { form.duration_measure + " días" }),
      ("Vence:", form.due_date),
    ))
  }
  dashed()
  align(center, {
    set text(size: px(6), ..line-box(1.2))
    par([*CUDE:* #breakable(document.unique_code)])
    v(px(3))
    qr-image(50%)
  })
  if document.notes != none {
    v(px(5))
    centered((text(style: "italic", plain(document.notes)),))
  }
  let nit = manufacturer.at("identification_number", default: none)
  let maker = (
    manufacturer.at("name", default: none),
    manufacturer.at("business_name", default: none),
    if nit != none { "NIT: " + nit },
  ).filter(value => value != none)
  let software = manufacturer.at("software_name", default: none)
  if maker.len() > 0 or software != none {
    v(px(5))
    centered(size: px(8), (
      if maker.len() > 0 { "Fabricante del software: " + maker.join(" - ") },
      if software != none { "Software: " + software },
    ))
  }
  if document.foot_note != none {
    v(px(3))
    centered(size: px(6), (plain(document.foot_note),))
  }
  if document.kind == "point-of-sale" {
    v(1.12 * px(10))
    centered(weight: "bold", ("GRACIAS POR SU COMPRA",))
  }
}
