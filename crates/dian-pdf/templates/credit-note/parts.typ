#import "/mpdf.typ": *
#import "/invoice/parts.typ": health-period-rows, health-tables, shared-sheet, spanish

#let red = rgb(255, 0, 0)

#let unaccented(text, accents) = if accents { text } else {
  text.replace("á", "a").replace("é", "e").replace("í", "i").replace("ó", "o").replace("ú", "u")
}

#let flow(parts) = {
  let lines = parts.join(" ").split("\n").map(plain)
  while lines.len() > 0 and lines.last() == "" {
    lines = lines.slice(0, -1)
  }
  for line in lines {
    par(line)
  }
}

#let issuer-lines(document, representation, accents: true, resolution: false, office-filter: false) = {
  let issuer = document.issuer
  let company = issuer.company
  let establishment = issuer.establishment
  {
    set text(size: px(14), ..line-box(1.2))
    par(plain(company.name))
    if establishment.name != none and not (office-filter and establishment.name == "Oficina Principal") {
      par(plain(establishment.name))
    }
  }
  set text(size: px(8), ..line-box(1.2))
  let nit = "NIT: " + company.identification_number + "-" + plain(company.dv) + " - " + company.regime
  if issuer.vat_responsibility != none and issuer.vat_responsibility != company.regime {
    nit += " - " + issuer.vat_responsibility
  }
  let parts = (nit + " - " + unaccented("Obligación: ", accents) + company.liabilities,)
  if issuer.identification_type != none {
    parts.push("Tipo Documento ID: " + issuer.identification_type + "\n")
  }
  if issuer.ica_rate != none and issuer.ica_rate != "100" {
    parts.push("TARIFA ICA: " + issuer.ica_rate + "‰")
  }
  if issuer.ica_rate != none and issuer.economic_activity != none {
    parts.push("-")
  }
  parts.push(if issuer.economic_activity != none { "ACTIVIDAD ECONOMICA: " + issuer.economic_activity + "\n" } else { "\n" })
  let zone = issuer.special_economic_zone
  if zone != none {
    let dash = zone.position("-")
    let year = if dash == none { "" } else { zone.slice(0, dash) }
    let society = zone.slice(calc.min(zone.len(), if dash == none { 1 } else { dash + 1 }))
    parts.push("Regimen ZESE Año: " + year + " " + unaccented("Constitución", accents) + " Sociedad Año: " + society + "\n")
  }
  if resolution {
    let record = document.resolution
    parts.push("Resolución de Facturación Electronica No. " + record.number + " \n")
    parts.push("de " + record.date + ", Rango " + record.from + " Al " + record.to + " - Vigencia Desde: " + record.valid_from + " Hasta: " + record.valid_to + "\n")
  }
  parts.push(representation + "\n")
  parts.push(if establishment.address != none { establishment.address } else { company.address } + " -")
  if establishment.municipality != none {
    parts.push(establishment.municipality + " - " + establishment.department + " -")
  } else {
    parts.push(company.municipality + " - " + company.department + " -")
  }
  parts.push(company.country)
  parts.push(unaccented("Teléfono", accents) + " - " + if establishment.phone != none { establishment.phone } else { company.phone } + "\n")
  parts.push("E-mail: " + if establishment.email != none { establishment.email } else { company.email } + " \n")
  flow(parts)
}

#let natural-image(source, max-width, max-height) = context {
  let size = measure(image(source))
  let width = size.width * 0.75
  let height = size.height * 0.75
  let factor = calc.min(1, max-width / width, max-height / height)
  image(source, width: width * factor, height: height * factor)
}

#let logo(fit: none) = {
  let source = sys.inputs.at("logo", default: none)
  if source != none {
    if fit == none {
      image(source, width: px(136))
    } else {
      box(width: fit.at(0), height: fit.at(1), align(right + horizon, natural-image(source, fit.at(0), fit.at(1))))
    }
  }
}

#let qr(width) = image(sys.inputs.qr, format: "svg", width: width)

#let labeled-footer(view, label, code-label, number: none, date: none, time: none) = {
  let document = view.document
  rule(below: px(4))
  v(px(3))
  block(width: 100%, align(center, {
    set text(size: px(10) * 0.65, ..line-box(1.4))
    let identifier = if number == none { document.prefix + " - " + document.number } else { number }
    par(label + identifier + " - Fecha y Hora de Generación: " + if date == none { document.date } else { date } + " - " + if time == none { document.time } else { time })
    par(code-label + document.unique_code)
    if document.at("foot_note", default: none) != none {
      v(px(3))
      par(plain(document.foot_note))
    }
  }))
}

#let header-grid(widths, cells, shrinking: 1) = shrink(shrinking, grid(
  columns: widths.map(width => width * 1fr),
  inset: (x: px(4), y: px(2)),
  align: horizon,
  ..cells,
))

#let note-header(view, title, issued, representation, accents: true, logo-fit: none, padded: true) = {
  let document = view.document
  header-grid((30, 40, 30), (
    align(center, {
      set text(size: px(10), ..line-box(1.2))
      title
      text(size: px(16), weight: "bold", fill: red, par(document.prefix + " - " + document.number))
      empty-line(px(10))
      text(size: px(11), weight: "bold", fill: red, par(issued + document.date))
      empty-line(px(10))
      text(size: px(8), {
        par(unaccented("Fecha Validación DIAN: ", accents) + document.date)
        par(unaccented("Hora Validación DIAN: ", accents) + document.time)
      })
    }),
    grid.cell(inset: (x: if padded { px(10) } else { px(4) }, y: if padded { 0pt } else { px(2) }), align(center, issuer-lines(document, representation, accents: accents))),
    align(right, logo(fit: logo-fit)),
  ))
}

#let rows-table(rows) = {
  set text(..line-box(1.2))
  grid(
    columns: 2,
    inset: (x: px(4), y: px(2)),
    align: left + horizon,
    ..rows.flatten(),
  )
}

#let customer-rows(document, accents: true, check-digit: true) = {
  let party = document.counterparty
  let city = if party.colombian { party.municipality + " - " + party.country } else { party.municipality + " - " + party.department + " - " + party.country }
  (
    ("CC o NIT:", party.identification_number + "-" + if check-digit { plain(party.dv) } else { "" }),
    ("Cliente:", plain(party.name)),
    (unaccented("Régimen:", accents), party.regime),
    ("Obligación:", party.liabilities),
    ("Dirección:", plain(party.address)),
    ("Ciudad:", city),
    (unaccented("Teléfono:", accents), plain(party.phone)),
    ("Email:", plain(party.email)),
  )
}

#let order-rows(document, accents: true) = {
  let order = document.order_reference
  let rows = ()
  if order != none and order.id != none {
    rows.push((unaccented("Número Pedido:", accents), order.id))
  }
  if order != none and order.issue_date != none {
    rows.push(("Fecha Pedido:", order.issue_date))
  }
  rows
}

#let payment-rows(document) = {
  let forms = document.payment_forms
  let first = forms.at(0, default: (form: "", method: "", duration_measure: none, due_date: none))
  (
    ("Forma de Pago:", first.form),
    ("Medios de Pago:", forms.map(form => par(form.method)).join()),
    ("Plazo Para Pagar:", plain(plain(first.duration_measure) + " Dias")),
    ("Fecha Vencimiento:", plain(first.due_date)),
  )
}

#let account-rows(document) = if document.account_number != none { (("Número de cuenta:", document.account_number),) } else { () }

#let health-labels(accents) = if accents { spanish } else {
  spanish + (health: spanish.health + (start: "Inicio Periodo Facturacion:", end: "Fin Periodo Facturacion:", modality: "Modalidad Contratacion: "))
}

#let health-section(document, accents) = if document.health != none {
  health-tables(document, health-labels(accents), shared-sheet, ("provider", "user", "contract", "authorization", "payments"), (12, 25, 25, 20, 18), ("provider", "contract", "payments"))
  empty-line(px(10), factor: 1)
}

#let customer-section(first, second, widths: (50, 40, 30), factor: 1.2019, first-align: horizon, first-size: none) = {
  set text(size: px(10))
  shrink(factor, grid(
    columns: widths.map(width => width * 1fr),
    inset: (x: px(4), y: px(2)),
    align: top,
    grid.cell(align: first-align, if first-size == none { rows-table(first) } else { text(size: first-size, rows-table(first)) }),
    grid.cell(inset: (left: px(10), right: px(4), y: px(2)), rows-table(second)),
    align(right, qr(px(150))),
  ))
}

#let reference-header(document) = {
  let reference = document.billing_reference
  if reference != none {
    html-table(columns: 1, header: ([
      #par("Referencia: " + reference.number + " - Fecha: " + plain(reference.issue_date))
      #par("CUFE: " + reference.unique_code)
    ],), rows: ())
    empty-line(px(10), factor: 1)
  }
}

#let percent-of(tax) = number-format(tax.percent) + "%"

#let tax-rows(taxes) = taxes.map(tax => (tax.name, number-format(tax.taxable_amount), percent-of(tax), number-format(tax.tax_amount)))

#let tax-table(taxes, aligned) = html-table(
  columns: 4,
  proportional: true,
  header: ("Tipo", "Base", "Porcentaje", "Valor"),
  aligns: if aligned { (left, right, right, right) } else { () },
  rows: tax-rows(taxes),
)

#let totals-section(document, rows, aligned: false, widths: (1fr, 1fr, 1fr)) = html-table(
  columns: widths,
  header: ("Impuestos", "Retenciones", "Totales"),
  rows: ((
    tax-table(document.taxes, aligned),
    tax-table(document.withholdings, aligned),
    html-table(columns: 2, proportional: true, header: ("Concepto", "Valor"), aligns: if aligned { (left, right) } else { () }, rows: rows),
  ),),
)

#let charge-rows(document) = {
  let totals = document.totals
  if totals.charge_total_amount == none or dec(totals.charge_total_amount) <= 0 { return () }
  document.allowance_charges.filter(charge => charge.charge_indicator).enumerate().map(((index, charge)) => (
    if charge.reason != none { charge.reason } else { "Cargo Global Nro: " + str(index + 1) },
    number-format(charge.amount),
  ))
}

#let sums(document) = (
  taxes: document.taxes.map(tax => dec(tax.tax_amount)).sum(default: decimal("0")),
  withholdings: document.withholdings.map(tax => dec(tax.tax_amount)).sum(default: decimal("0")),
  line-discounts: document.lines.filter(line => line.allowance_charges.len() > 0).map(line => dec(line.allowance_charges.first().amount)).sum(default: decimal("0")),
)

#let justified-notes(document) = if plain(document.notes) != "" {
  set par(justify: true, linebreaks: "simple", justification-limits: (spacing: (min: 100%, max: 1000%)))
  text(size: px(9), style: "italic", par(plain(document.notes)))
}

#let words-section(document, words) = {
  set text(..line-box(1.2))
  pad(x: px(4), y: px(2), {
    text(size: px(12), weight: "bold", par("NOTAS:"))
    text(size: px(9), style: "italic", par(plain(document.notes)))
    empty-line(px(10))
    text(size: px(12), par[#text(weight: "bold")[SON: ]#words M/CTE\*\*\*\*\*\*\*\*\*.])
  })
}

#let inquiry(document) = "CUALQUIER INQUIETUD SOBRE ESTE DOCUMENTO AL TELEFONO " + document.issuer.company.phone + " o al e-mail " + document.issuer.company.email

#let line-figures(line) = {
  let quantity = dec(line.quantity)
  let extension = dec(line.line_extension_amount)
  let charge = line.allowance_charges.at(0, default: none)
  let taxed = line.taxes.len() > 0
  (
    quantity: quantity,
    extension: extension,
    charged: charge != none,
    taxed: taxed,
    discount: if charge != none { dec(charge.amount) } else { decimal("0") },
    tax: if taxed { dec(line.taxes.first().tax_amount) } else { decimal("0") },
    unit: (extension + if charge != none { dec(charge.amount) } else { decimal("0") }) / quantity,
  )
}

#let description-with-note(line) = {
  par(plain(line.description))
  if line.notes != none { text(size: px(7), style: "italic", par("Nota: " + plain(line.notes))) }
}

#let note-totals(document, discounts, total, charges: true) = {
  let totals = document.totals
  let sum = sums(document)
  (
    ("Nro Lineas:", str(document.lines.len())),
    ("Base:", number-format(totals.line_extension_amount)),
    ("Impuestos:", number-format(sum.taxes)),
    ("Retenciones:", number-format(sum.withholdings)),
    ..if discounts == "split" {
      (("Descuentos En Lineas:", number-format(sum.line-discounts)), ("Descuentos Globales:", number-format(totals.allowance_total_amount)))
    } else {
      (("Descuentos:", number-format(totals.allowance_total_amount)),)
    },
    ..if charges { charge-rows(document) } else { () },
    ("Total Nota:", number-format(total)),
  )
}

#let gross-total(document) = {
  let totals = document.totals
  let gross = document.issuer.ica_rate != none and totals.allowance_total_amount != none
  (gross: gross, amount: dec(totals.payable_amount) + if gross { dec(totals.allowance_total_amount) } else { decimal("0") })
}

#let confirmation(document) = block(height: px(120), width: 100%, {
  if document.payment_confirmation {
    par(inquiry(document))
    empty-line(px(10), factor: 1)
    par[FIRMA ACEPTACIÓN:]
    par[CC:]
    par[FECHA:]
  }
})

#let note-body(view, accents: true, columns: (), cells: none, aligned: false, discounts: "single", total: none, charges: true, supplier: false, check-digit: true) = {
  let document = view.document
  let gross = gross-total(document)
  if document.head_note != none {
    html-table(columns: 1, header: (plain(document.head_note),), rows: ())
  }
  let rows = customer-rows(document, accents: accents, check-digit: check-digit)
  customer-section(
    if supplier { rows.enumerate().map(((index, row)) => if index == 1 { ("Proveedor:", row.at(1)) } else { row }) } else { rows },
    order-rows(document, accents: accents) + health-period-rows(document, health-labels(accents)),
  )
  empty-line(px(10), factor: 1)
  reference-header(document)
  health-section(document, accents)
  html-table(
    columns: columns.len(),
    proportional: true,
    header: columns,
    aligns: (left, left, left) + (right,) * (columns.len() - 3),
    rows: document.lines.enumerate().map(((index, line)) => cells(line, index + 1)),
  )
  empty-line(px(10), factor: 1)
  let amount = if total == none { gross.amount } else { total }
  totals-section(document, note-totals(document, discounts, amount, charges: charges), aligned: aligned)
  empty-line(px(10), factor: 1)
  words-section(document, if total == none and gross.gross { view.words.gross } else { view.words.payable })
  confirmation(document)
}

#let padded-reference(document) = {
  let reference = document.billing_reference
  if reference != none {
    html-table(columns: 1, rows: ((table.cell(inset: (x: 0.375pt, y: px(15) + 0.375pt), align(center, text(size: px(10), weight: "bold", {
      par("Referencia: " + reference.number + " - Fecha: " + plain(reference.issue_date))
      par("CUFE: " + reference.unique_code)
    }))),),))
    empty-line(px(10), factor: 1)
  }
}

#let full-rows-table(rows) = {
  set text(..line-box(1.2))
  grid(
    columns: (auto, 1fr),
    inset: (x: px(4), y: px(2)),
    align: left + horizon,
    ..rows.flatten(),
  )
}

#let debit-confirmation(document) = {
  if document.payment_confirmation {
    set text(..line-box(1.2))
    pad(x: px(4), y: px(2), {
      text(size: px(12), style: "italic", par(inquiry(document)))
      empty-line(px(10))
      text(size: px(10), weight: "bold", {
        par[FIRMA ACEPTACIÓN:]
        empty-line(px(10))
        par[CC:]
        empty-line(px(10))
        par[FECHA:]
      })
    })
  }
}

#let percent-grid(percentages, cells, insets, size: px(10)) = layout(region => {
  set text(size: size)
  let natural = cells.zip(insets).map(((cell, inset)) => measure(text(size: size, cell)).width + inset.left + inset.right)
  let wanted = natural.zip(percentages).map(((width, percentage)) => width * 100 / percentage)
  let total = calc.min(region.width, calc.max(..wanted))
  grid(
    columns: percentages.map(percentage => total * percentage / 100),
    align: top,
    ..cells.zip(insets).map(((cell, inset)) => grid.cell(inset: inset, cell)),
  )
})

#let fitted-grid(percentages, cells, insets, aligns, minimums) = layout(region => {
  let width = region.width
  let required = minimums.zip(insets, percentages).map(((minimum, inset, percentage)) => calc.max(
    width * percentage / 100,
    minimum + inset.left + inset.right,
  ))
  let factor = calc.max(1, required.sum() / width)
  shrink(factor, grid(
    columns: required.map(column => column / required.sum() * factor * width),
    ..cells.zip(insets, aligns).map(((cell, inset, alignment)) => grid.cell(inset: inset, align: alignment + top, cell)),
  ))
})

#let scaled-percent-grid(percentages, cells, insets, minimums, size: px(10)) = layout(region => {
  let natural = cells.zip(insets).map(((cell, inset)) => measure(text(size: size, cell)).width + inset.left + inset.right)
  let least = minimums.zip(insets).map(((minimum, inset)) => minimum + inset.left + inset.right)
  let required = calc.max(..least.zip(percentages).map(((width, percentage)) => width * 100 / percentage))
  let preferred = calc.max(..natural.zip(percentages).map(((width, percentage)) => width * 100 / percentage))
  let factor = calc.max(1, required / region.width)
  let total = calc.min(region.width * factor, calc.max(required, preferred))
  shrink(factor, {
    set text(size: size)
    grid(
      columns: percentages.map(percentage => total * percentage / 100),
      align: top,
      ..cells.zip(insets).map(((cell, inset)) => grid.cell(inset: inset, cell)),
    )
  })
})
