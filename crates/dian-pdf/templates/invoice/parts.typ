#import "/mpdf.typ": *

#let spanish = (
  invoice: "FACTURA ELECTRONICA DE VENTA",
  number: "Nro: ",
  issued: "Fecha Emisión: ",
  validation-date: "Fecha Validación DIAN: ",
  validation-time: "Hora Validación DIAN: ",
  liability: "Obligación: ",
  identification-type: "Tipo Documento ID: ",
  ica: "TARIFA ICA: ",
  activity: "ACTIVIDAD ECONOMICA: ",
  zone-year: "Regimen ZESE Año: ",
  zone-society: " Constitución Sociedad Año: ",
  resolution: "Resolución de Facturación Electrónica No. ",
  resolution-date: "de ",
  prefix: ", Prefijo: ",
  range: ", Rango ",
  range-to: " Al ",
  valid-from: "- Vigencia Desde: ",
  valid-to: " Hasta: ",
  representation: "REPRESENTACION GRAFICA DE FACTURA ELECTRONICA",
  phone: "Teléfono - ",
  mail: "E-mail: ",
  zone-warning: "FAVOR ABSTENERSE DE PRACTICAR RETENCION EN LA FUENTE REGIMEN ESPECIAL DECRETO 2112 DE 2019",
  sale-footer: "Factura Electronica de Venta No: ",
  contingency-footer: "Factura Electronica de Contingencia No: ",
  generated: " - Fecha y Hora de Generación: ",
  identification: "CC o NIT:",
  customer: "Cliente:",
  regime: "Régimen:",
  obligation: "Obligación:",
  address: "Dirección:",
  city: "Ciudad:",
  telephone: "Teléfono:",
  email: "Email:",
  payment-form: "Forma de Pago:",
  payment-methods: "Medios de Pago:",
  term: "Plazo Para Pagar:",
  days: " Dias",
  due-date: "Fecha Vencimiento:",
  seller: "Vendedor:",
  order-number: "Número Pedido:",
  order-date: "Fecha Pedido:",
  account: "Número de cuenta:",
  delivery-terms: "Terminos de Entrega:",
  destination: "Destino",
  currency: "Tipo Moneda:",
  code: "Código",
  description: "Descripción",
  purchase-order: "Orden de compra",
  quantity: "Cantidad",
  unit-value: "Val. Unit",
  tax: "IVA/IC",
  discount: "Dcto",
  item-value: "Val. Item",
  lot: "Lote:",
  expires: "Vence:",
  taxes: "Impuestos",
  withholdings: "Retenciones",
  totals: "Totales",
  type: "Tipo",
  base: "Base",
  percent: "Porcentaje",
  value: "Valor",
  concept: "Concepto",
  lines: "Nro Lineas:",
  base-total: "Base:",
  taxes-total: "Impuestos:",
  withholdings-total: "Retenciones:",
  line-discounts: "Descuentos En Lineas:",
  global-discounts: "Descuentos Globales:",
  global-charge: "Cargo Global Nro: ",
  balance: "Saldo Anterior:",
  net: "Total Factura - Descuentos:",
  payable: "Total a Pagar",
  words: "SON",
  words-suffix: " M/CTE*********.",
  bank-title: "Cuentas bancarias para pago",
  bank: "Banco",
  bank-number: "Número de Cuenta",
  bank-warning: "El pago debe realizarse únicamente a la cuenta bancaria indicada, no asumimos responsabilidad por consignaciones a otras cuentas.",
  notes: "NOTAS:",
  report: (phone, email) => "INFORME EL PAGO AL TELEFONO " + phone + " o al e-mail " + email,
  signature: "FIRMA ACEPTACIÓN:",
  signer: "CC:",
  signed: "FECHA:",

  health: (
    start: "Inicio Periodo Facturación:",
    end: "Fin Periodo Facturación:",
    title: "INFORMACION REFERENCIAL SECTOR SALUD",
    provider: "Cod Prestador",
    user: "Datos Usuario",
    contract: "Info. Contrat./Cobertura",
    authorization: "Nros. Autoriz./MIPRES",
    payments: "Info. de Pagos",
    identification: "Nro ID: ",
    name: "Nombre: ",
    document-type: "Tipo Documento: ",
    modality: "Modalidad Contratación: ",
    contract-number: "Nro. Contrato: ",
    coverage: "Cobertura: ",
    authorizations: "Nros Autorización: ",
    mipres: "Nro MIPRES: ",
    mipres-delivery: "Entrega MIPRES: ",
    policy: "Nro Poliza: ",
    co-payment: "Copago: ",
    moderating-fee: "Cuota Moderardora: ",
    shared-payment: "Pagos Compartidos: ",
    advance-payment: "Anticipos: ",
  ),
)

#let english = spanish + (
  invoice: "ELECTRONIC SALES INVOICE",
  number: "No: ",
  issued: "Issue Date: ",
  validation-date: "DIAN Validation Date: ",
  validation-time: "DIAN Validation Time: ",
  liability: "Liability: ",
  identification-type: "Document ID Type: ",
  ica: "ICA RATE: ",
  activity: "ECONOMIC ACTIVITY: ",
  zone-year: "ZESE Regime Year: ",
  zone-society: " Company Constitution Year: ",
  resolution: "Electronic Billing Resolution No. ",
  resolution-date: "of ",
  prefix: ", Prefix: ",
  range: ", Range ",
  range-to: " To ",
  valid-from: "- Valid From: ",
  valid-to: " To: ",
  representation: "GRAPHIC REPRESENTATION OF ELECTRONIC INVOICE",
  phone: "Phone - ",
  zone-warning: "PLEASE REFRAIN FROM WITHHOLDING AT SOURCE SPECIAL REGIME DECREE 2112 OF 2019",
  sale-footer: "Electronic Sales Invoice No: ",
  contingency-footer: "Contingency Electronic Invoice No: ",
  generated: " - Generation Date and Time: ",
  identification: "ID or NIT:",
  customer: "Customer:",
  regime: "Regime:",
  obligation: "Liability:",
  address: "Address:",
  city: "City:",
  telephone: "Phone:",
  payment-form: "Payment Method:",
  payment-methods: "Means of Payment:",
  term: "Term to Pay:",
  days: " Days",
  due-date: "Due Date:",
  seller: "Seller:",
  order-number: "Order Number:",
  order-date: "Order Date:",
  account: "Account Number:",
  delivery-terms: "Delivery Terms:",
  destination: "Destination",
  currency: "Currency Type:",
  code: "Code",
  description: "Description",
  purchase-order: "Purchase Order",
  quantity: "Quantity",
  unit-value: "Unit Value",
  tax: "VAT/IC",
  discount: "Discount",
  item-value: "Item Value",
  lot: "Lot:",
  expires: "Expires:",
  taxes: "Taxes",
  withholdings: "Withholdings",
  totals: "Totals",
  type: "Type",
  percent: "Percent",
  value: "Amount",
  concept: "Concept",
  lines: "Line Count:",
  taxes-total: "Taxes:",
  withholdings-total: "Withholdings:",
  line-discounts: "Line Discounts:",
  global-discounts: "Global Discounts:",
  global-charge: "Global Charge No: ",
  balance: "Previous Balance:",
  net: "Invoice Total - Discounts:",
  payable: "Total to Pay",
  words: "AMOUNT IN WORDS",
  words-suffix: " *********.",
  bank-title: "Bank accounts for payment",
  bank: "Bank",
  bank-number: "Account Number",
  bank-warning: "Payment must be made only to the indicated bank account. We are not responsible for deposits to other accounts.",
  notes: "NOTES:",
  report: (phone, email) => "PLEASE REPORT PAYMENT TO PHONE " + phone + " or email " + email,
  signature: "ACCEPTANCE SIGNATURE:",
  signer: "ID:",
  signed: "DATE:",

  health: (
    start: "Billing Period Start:",
    end: "Billing Period End:",
    title: "HEALTH SECTOR REFERENCE INFORMATION",
    provider: "Provider Code",
    user: "User Data",
    contract: "Contract/Coverage Info",
    authorization: "Authorization/MIPRES Nos.",
    payments: "Payment Info",
    identification: "ID No: ",
    name: "Name: ",
    document-type: "Document Type: ",
    modality: "Contracting Modality: ",
    contract-number: "Contract No: ",
    coverage: "Coverage: ",
    authorizations: "Authorization Nos.: ",
    mipres: "MIPRES No: ",
    mipres-delivery: "MIPRES Delivery: ",
    policy: "Policy No: ",
    co-payment: "Copayment: ",
    moderating-fee: "Moderating Fee: ",
    shared-payment: "Shared Payments: ",
    advance-payment: "Advances: ",
  ),
)

#let shared-sheet = (
  body: px(10),
  body-line: 1,
  rem: px(10),
  company: px(14),
  company-lines: px(8),
  reference: px(8),
  strong: "regular",
  fit: false,
  color: none,
  footer: 0.65,
  footer-line: 1.4,
  footer-gap: px(3),
  footer-align: center,
  cell: px(8),
  padding: (x: px(4), y: px(6)),
  stripes: true,
  aligned: none,
  thead: none,
  proportional: false,
)

#let wide-sheet = shared-sheet + (company-lines: px(10), footer: 0.85, cell: px(10), stripes: false)

#let sheets = (
  "1": shared-sheet + (body: px(8), body-line: 1.1, rem: px(8), company: px(10), company-lines: px(7), padding: (x: px(1), y: px(1)), stripes: false, aligned: px(8), proportional: true),
  "2": wide-sheet,
  "5": wide-sheet,
  "6": wide-sheet,
  "7": shared-sheet + (body: px(13), rem: px(13), company: px(10), company-lines: px(10), reference: px(10), strong: "bold", fit: true, color: rgb("#222222"), footer: 1.3, footer-line: 1.33, footer-gap: 1.12 * px(13), footer-align: left),
  "8": wide-sheet,
)

#let sheet(view) = {
  let own = view.layout.stylesheet
  if own == none { shared-sheet } else { sheets.at(str(own), default: shared-sheet) }
}

#let sheet-table(sheet, ..arguments) = css-table(size: sheet.cell, padding: sheet.padding, stripes: sheet.stripes, header-fill: sheet.thead, ..arguments)

#let nowrap(label) = label.replace(" ", "\u{a0}")

#let flow-lines(parts) = {
  let lines = parts.join(" ").split("\n").map(plain)
  while lines.len() > 0 and lines.last() == "" {
    lines = lines.slice(0, -1)
  }
  for line in lines {
    par(if line == "" { "\u{200B}" } else { line })
  }
}

#let zone-years(zone) = {
  let dash = zone.position("-")
  (
    if dash == none { "" } else { zone.slice(0, dash) },
    zone.slice(calc.min(zone.len(), if dash == none { 1 } else { dash + 1 })),
  )
}

#let address-line(issuer, labels) = {
  let company = issuer.company
  let establishment = issuer.establishment
  let place = if establishment.municipality != none { (establishment.municipality, establishment.department) } else { (company.municipality, company.department) }
  (
    if establishment.address != none { establishment.address } else { company.address },
    "-",
    place.first(),
    "-",
    place.last(),
    "-",
    company.country,
    labels.phone + if establishment.phone != none { establishment.phone } else { company.phone },
  ).join(" ")
}

#let issuer-email(issuer) = if issuer.establishment.email != none { issuer.establishment.email } else { issuer.company.email }

#let company-name(document, size, weight: "regular") = {
  set text(size: size, weight: weight, ..line-box(1.2))
  let establishment = document.issuer.establishment.name
  par(plain(document.issuer.company.name))
  if establishment != none and establishment != "Oficina Principal" {
    par(plain(establishment))
  }
}

#let company-lines(document, labels, size: px(8)) = {
  let issuer = document.issuer
  let company = issuer.company
  let resolution = document.resolution
  set text(size: size, ..line-box(1.2))
  let nit = "NIT: " + company.identification_number + "-" + plain(company.dv) + " - " + company.regime
  if issuer.vat_responsibility != none and issuer.vat_responsibility != company.regime {
    nit += " - " + issuer.vat_responsibility
  }
  let parts = (nit + " - " + labels.liability + company.liabilities,)
  if issuer.identification_type != none {
    parts.push(labels.identification-type + issuer.identification_type + "\n")
  }
  if issuer.ica_rate != none and issuer.ica_rate != "100" {
    parts.push(labels.ica + issuer.ica_rate + "‰")
  }
  if issuer.ica_rate != none and issuer.economic_activity != none {
    parts.push("-")
  }
  parts.push(if issuer.economic_activity != none { labels.activity + issuer.economic_activity + "\n" } else { "\n" })
  let zone = issuer.special_economic_zone
  if zone != none {
    let (year, society) = zone-years(zone)
    parts.push(labels.zone-year + year + labels.zone-society + society + "\n")
  }
  parts.push(labels.resolution + resolution.number + " \n")
  parts.push(labels.resolution-date + resolution.date + labels.prefix + resolution.prefix + labels.range + resolution.from + labels.range-to + resolution.to)
  parts.push(labels.valid-from + resolution.valid_from + labels.valid-to + resolution.valid_to + "\n")
  parts.push(labels.representation + "\n")
  parts.push(address-line(issuer, labels) + "\n")
  parts.push(labels.mail + issuer-email(issuer) + " \n")
  if zone != none {
    parts.push(labels.zone-warning)
  }
  flow-lines(parts)
}

#let natural-image(source, max-width, max-height) = context {
  let size = measure(image(source))
  let width = size.width * 0.75
  let height = size.height * 0.75
  let factor = calc.min(1, max-width / width, max-height / height)
  image(source, width: width * factor, height: height * factor)
}

#let logo-box(width: px(150), height: px(70)) = {
  let logo = sys.inputs.at("logo", default: none)
  if logo != none {
    box(width: width, height: height, align(right + horizon, natural-image(logo, width, height)))
  }
}

#let qr-image(width) = box(width: width, layout(region => {
  let modules = int(str(sys.inputs.qr).match(regex("width=\"(\\d+)\"")).captures.first())
  let pixels = 220
  let quiet = region.width * (1 - calc.floor(pixels / modules) * modules / pixels) / 2
  pad(x: quiet, y: quiet, image(sys.inputs.qr, format: "svg", width: region.width - 2 * quiet))
}))

#let boxed(body, size) = box(stroke: px(1) + black, outset: (x: px(0.7), top: px(0.5)), text(size: size, weight: "bold", body))

#let piece(value, size, weight: "regular", style: "normal", spaced: false) = (value: plain(value), size: size, weight: weight, style: style, spaced: spaced)

#let slot(..pieces, align: left, span: 1) = (pieces: pieces.pos().filter(piece => piece != none), align: align, span: span)

#let styled-piece(piece, value) = text(size: piece.size, weight: piece.weight, style: piece.style, value)

#let piece-maximum(piece) = measure(styled-piece(piece, piece.value + if piece.spaced { " " } else { "" })).width

#let piece-minimum(piece) = calc.max(0pt, ..piece.value.split(" ").map(word => measure(styled-piece(piece, word)).width))

#let table-extents(rows, count, padding) = {
  let single = rows.filter(row => row.all(entry => entry.span == 1))
  let extent(measured) = range(count).map(index => 2 * padding.x + calc.max(0pt, ..single.filter(row => row.len() > index).map(row => calc.max(0pt, ..row.at(index).pieces.map(measured)))))
  (extent(piece-maximum), extent(piece-minimum))
}

#let table-span(widths, shares) = if shares.all(share => share == none) { widths.sum() } else {
  let fixed = widths.zip(shares).filter(((width, share)) => share != none)
  let free = widths.zip(shares).filter(((width, share)) => share == none).map(((width, share)) => width)
  calc.max(..fixed.map(((width, share)) => width / share), ..if free.len() > 0 { (free.sum() / (1 - fixed.map(((width, share)) => share).sum()),) })
}

#let fitted-widths(extents, shares, available, full: false) = {
  let (maximums, minimums) = extents
  let minimum = table-span(minimums, shares)
  let total = if minimum > available { minimum } else if full { available } else { calc.min(available, table-span(maximums, shares)) }
  let widths = if shares.all(share => share == none) { shared-widths(extents, total, full) } else {
    let rest = total * (1 - shares.filter(share => share != none).sum())
    let free = range(shares.len()).filter(index => shares.at(index) == none)
    let spread = if free.len() > 0 { shared-widths((free.map(index => maximums.at(index)), free.map(index => minimums.at(index))), rest, false) } else { () }
    shares.enumerate().map(((index, share)) => if share != none { share * total } else { spread.at(free.position(other => other == index)) })
  }
  (widths: widths, factor: calc.max(1, minimum / available))
}

#let fitted-table(rows, shares, available, padding: (x: px(4), y: px(2)), full: false, valign: horizon, heading: 0, heading-fill: none, heading-rule: none) = context {
  let fit = fitted-widths(table-extents(rows, shares.len(), padding), shares, available, full: full)
  let ruled = heading-rule != none
  let body = {
    set text(..line-box(1.2))
    table(
      columns: fit.widths,
      inset: padding,
      stroke: none,
      ..rows.enumerate().map(((y, row)) => row.map(entry => table.cell(
        colspan: entry.span,
        align: entry.align + valign,
        fill: if y < heading { heading-fill },
        inset: if y < heading and ruled { (x: padding.x, y: padding.y + heading-rule.thickness) } else { padding },
        stroke: if y < heading and ruled { (top: heading-rule, bottom: heading-rule) },
        entry.pieces.map(piece => par(styled-piece(piece, piece.value))).join(),
      ))).flatten(),
    )
    if ruled { v(heading-rule.thickness) }
  }
  if fit.factor > 1 { shrink(fit.factor, body) } else { body }
}

#let image-line(body) = text(top-edge: "baseline", bottom-edge: "baseline", body)

#let broken-lines(value, width, size, weight: "regular") = {
  let width-of(chunk) = measure(text(size: size, weight: weight, chunk)).width
  let lines = ()
  let current = ""
  for word in plain(value).split(" ") {
    let candidate = if current == "" { word } else { current + " " + word }
    if width-of(candidate) <= width {
      current = candidate
    } else {
      if current != "" { lines.push(current) }
      current = ""
      for character in word.clusters() {
        if current != "" and width-of(current + character) > width {
          lines.push(current)
          current = ""
        }
        current += character
      }
    }
  }
  if current != "" { lines.push(current) }
  lines
}

#let boxed-lines(value, size, width) = {
  let lines = broken-lines(value, width, size, weight: "bold")
  let side = px(1) + black
  for (index, line) in lines.enumerate() {
    par(box(
      stroke: (left: side, right: side, top: if index == 0 { side }, bottom: if index == lines.len() - 1 { side }),
      outset: (x: px(0.7), top: px(0.5)),
      text(size: size, weight: "bold", line),
    ))
  }
}

#let header-minimum(view, labels, reference-size, number-size, date-size, name-size, lines-size, weight) = {
  let document = view.document
  let widest(value, size, bold: false) = piece-minimum(piece(value, size, weight: if bold { "bold" } else { "regular" }))
  let left = calc.max(
    widest(labels.invoice, reference-size, bold: weight == "bold"),
    widest(document.prefix + " - " + document.number, number-size, bold: true) + px(1),
    widest(labels.issued + document.date, date-size, bold: true) + px(1),
    widest(labels.validation-date + document.date + " " + labels.validation-time + document.time, reference-size),
  )
  let issuer = document.issuer
  let middle = calc.max(
    widest(issuer.company.name, name-size, bold: weight == "bold"),
    widest((labels.representation, address-line(issuer, labels), labels.mail + issuer-email(issuer)).join(" "), lines-size),
  )
  let logo = sys.inputs.at("logo", default: none)
  (left, middle, if logo != none { px(150) } else { 0pt })
}

#let classic-header(view, labels, widths: (23, 60, 25), shrink-factor: 1.0811, reference-size: auto, number-size: px(14), date-size: px(11), split-validation: true, name-size: auto, lines-size: auto, padding: 1, logo: (px(150), px(70)), closing-rule: false) = context {
  let document = view.document
  let style = sheet(view)
  let page = view.layout.page
  let reference-size = if reference-size == auto { style.reference } else { reference-size }
  let name-size = if name-size == auto { style.company } else { name-size }
  let lines-size = if lines-size == auto { style.company-lines } else { lines-size }
  let insets = (2 * px(4), 2 * padding * style.rem, 2 * px(4))
  let available = (page.width - page.left - page.right) * 1mm
  let columns = if style.fit {
    let minimums = header-minimum(view, labels, reference-size, number-size, date-size, name-size, lines-size, style.strong)
    widths.zip(minimums, insets).map(((share, minimum, inset)) => calc.max(share / 100 * available, minimum + inset))
  } else { widths.map(width => width * 1fr) }
  let factor = if style.fit { columns.sum() / available } else { shrink-factor }
  let boxed-value(value, size) = if style.fit { boxed-lines(value, size, columns.first() - insets.first()) } else { par(boxed(value, size)) }
  let content = {
    set text(fill: style.color) if style.color != none
    grid(
      columns: columns,
      inset: (x: px(4), y: px(2)),
      {
        set align(center)
        set text(size: reference-size, ..line-box(1.2))
        par(text(weight: style.strong, labels.invoice))
        empty-line(reference-size)
        boxed-value(document.prefix + " - " + document.number, number-size)
        empty-line(reference-size)
        boxed-value(labels.issued + document.date, date-size)
        empty-line(reference-size)
        if split-validation {
          par(labels.validation-date + document.date)
          par(labels.validation-time + document.time)
        } else {
          par(labels.validation-date + document.date + " " + labels.validation-time + document.time)
        }
      },
      grid.cell(inset: (x: padding * style.rem, y: 0pt), align(center, {
        company-name(document, name-size, weight: style.strong)
        company-lines(document, labels, size: lines-size)
      })),
      align(right, logo-box(width: logo.first(), height: logo.last())),
    )
  }
  if factor > 1 { shrink(factor, content) } else { content }
  if closing-rule == true {
    rule()
  } else if closing-rule != false {
    rule(above: closing-rule)
  }
}

#let classic-footer(view, labels, size: px(10), below: px(4), extra: ()) = context {
  let document = view.document
  let style = sheet(view)
  let page = view.layout.page
  let width = (page.width - page.left - page.right) * 1mm
  let size = size * style.footer
  let contingency = document.kind == "contingency-invoice"
  let title = if contingency { "CUDE: " } else { "CUFE: " }
  set text(fill: style.color) if style.color != none
  rule(below: below)
  v(style.footer-gap)
  set text(size: size, ..line-box(style.footer-line))
  block(width: 100%, align(style.footer-align, {
    par(if contingency { labels.contingency-footer } else { labels.sale-footer } + document.prefix + " - " + document.number + labels.generated + document.date + " - " + document.time)
    if measure(text(size: size, title) + text(size: size, weight: style.strong, document.unique_code)).width <= width {
      par(title + text(weight: style.strong, document.unique_code))
    } else {
      par(title.trim())
      broken-lines(document.unique_code, width, size, weight: style.strong).map(line => par(text(weight: style.strong, line))).join()
    }
    if not contingency {
      for line in extra {
        par(line)
      }
    }
    if document.foot_note != none {
      v(px(3))
      par(plain(document.foot_note))
    }
  }))
}

#let label-table(rows) = {
  set text(..line-box(1.2))
  grid(
    columns: 2,
    inset: (x: px(4), y: px(2)),
    align: left + horizon,
    ..rows.map(((label, value)) => (label, value)).flatten(),
  )
}

#let city(party) = if party.colombian { party.municipality + " - " + party.country } else { party.municipality + " - " + party.department + " - " + party.country }

#let customer-rows(document, labels) = {
  let party = document.counterparty
  (
    (labels.identification, party.identification_number + "-" + plain(party.dv)),
    (labels.customer, plain(party.name)),
    (labels.regime, party.regime),
    (labels.obligation, party.liabilities),
    (labels.address, plain(party.address)),
    (labels.city, city(party)),
    (labels.telephone, plain(party.phone)),
    (labels.email, plain(party.email)),
  )
}

#let first-form(document) = document.payment_forms.at(0, default: (form: "", method: "", duration_measure: none, due_date: none))

#let health-period-rows(document, labels) = if document.health == none { () } else {
  ((labels.health.start, plain(document.health.period_start_date)), (labels.health.end, plain(document.health.period_end_date)))
}

#let health-columns(user, labels) = {
  let health = labels.health
  let complete = (user.identification_number, user.first_name, user.surname, user.identification_type).all(value => value not in (none, ""))
  let coverage = health.coverage + plain(user.coverage)
  (
    provider: (plain(user.provider_code),),
    user: if complete {
      (
        health.identification + plain(user.identification_number),
        health.name + plain((user.first_name, user.middle_name, user.surname, user.second_surname).map(plain).join(" ")),
        health.document-type + plain(user.identification_type),
        coverage,
      )
    } else { (health.identification, health.name, health.document-type, coverage) },
    contract: (health.modality + plain(user.contracting_payment_method), health.contract-number + plain(user.contract_number), coverage),
    authorization: (health.authorizations + plain(user.authorization_numbers), health.mipres + plain(user.mipres), health.mipres-delivery + plain(user.mipres_delivery), health.policy + plain(user.policy_number)),
    payments: (
      health.co-payment + number-format(user.co_payment),
      health.moderating-fee + number-format(user.moderating_fee),
      health.shared-payment + number-format(user.shared_payment),
      health.advance-payment + number-format(user.advance_payment),
    ),
  )
}

#let health-keys = ("provider", "user", "contract", "authorization", "payments")

#let health-widths = (12, 25, 25, 20, 18)

#let health-tables(document, labels, style, headers, widths, cells) = {
  sheet-table(style, columns: 1, header: (labels.health.title,), rows: ())
  sheet-table(
    style,
    columns: widths.map(width => width * 1fr),
    header: headers.map(key => labels.health.at(key)),
    rows: document.health.users.map(user => {
      let columns = health-columns(user, labels)
      cells.map(key => columns.at(key).map(line => par(text(size: px(8), line))).join()) + ("",) * (headers.len() - cells.len())
    }),
  )
}

#let payment-rows(document, labels, guarded: true) = {
  let rows = ()
  let forms = document.payment_forms
  if forms.len() > 0 or not guarded {
    let first = first-form(document)
    rows.push((labels.payment-form, first.form))
    rows.push((labels.payment-methods, forms.map(form => par(form.method)).join()))
    rows.push((labels.term, plain(first.duration_measure) + labels.days))
    rows.push((labels.due-date, plain(first.due_date)))
  }
  if document.seller_name != none {
    rows.push((labels.seller, document.seller_name))
  }
  let order = document.order_reference
  if order != none and order.id != none {
    rows.push((labels.order-number, order.id))
  }
  if order != none and order.issue_date != none {
    rows.push((labels.order-date, order.issue_date))
  }
  rows += health-period-rows(document, labels)
  if document.account_number != none {
    rows.push((labels.account, document.account_number))
  }
  rows
}

#let export-rows(export, labels) = (
  (labels.delivery-terms, plain(export.loss_risk_responsibility_code) + " - " + plain(export.loss_risk)),
  ("T.R.M:", if export.declared_exchange_rate != none { number-format(export.declared_exchange_rate) } else { "0.00" }),
  (labels.destination, plain(export.destination)),
  (labels.currency, plain(export.currency)),
)

#let sum-of(items) = items.map(item => dec(item.tax_amount)).sum(default: decimal("0"))

#let amounts(document) = {
  let withholdings = sum-of(document.withholdings)
  let balance = dec(document.previous_balance)
  let payable = dec(document.totals.payable_amount)
  (
    taxes: sum-of(document.taxes),
    withholdings: withholdings,
    balance: balance,
    payable: payable,
    allowances: dec(document.totals.allowance_total_amount),
    due: payable + balance - withholdings,
    line-discounts: document.lines.filter(line => line.allowance_charges.len() > 0).map(line => dec(line.allowance_charges.first().amount)).sum(default: decimal("0")),
  )
}

#let percent-cell(tax) = if tax.percent != none {
  number-format(tax.percent) + "%"
} else if tax.per_unit_amount != none and tax.base_unit_measure != none {
  number-format(tax.per_unit_amount) + " x " + number-format(tax.base_unit_measure)
} else { "-" }

#let discount-percent(line, guarded: true) = {
  let charge = line.allowance_charges.at(0, default: none)
  if charge != none and (not guarded or dec(charge.base_amount) != 0) {
    number-format(dec(charge.amount) * 100 / dec(charge.base_amount))
  } else { "0.00" }
}

#let aiu = ("Administración", "Imprevisto", "Utilidad")

#let tax-section(taxes, labels, usd) = (
  header: (labels.type, labels.base, ..if usd != none { (labels.base + " USD",) }, labels.percent, labels.value, ..if usd != none { (labels.value + " USD",) }),
  aligns: (left, right, right, right, right, right),
  rows: taxes.map(tax => (
    tax.name,
    number-format(tax.taxable_amount),
    ..if usd != none { (number-format(dec(tax.taxable_amount) / usd),) },
    percent-cell(tax),
    number-format(tax.tax_amount),
    ..if usd != none { (number-format(dec(tax.tax_amount) / usd),) },
  )),
)

#let section-minimum(section, style) = if type(section) == content { measure(text(size: style.cell, section)).width } else {
  let chrome = 2 * style.padding.x + 0.75pt
  let minimums = range(section.header.len()).map(_ => chrome)
  for (row, bold) in ((section.header, true),) + section.rows.map(row => (row, false)) {
    for (index, cell) in row.enumerate() {
      minimums.at(index) = calc.max(minimums.at(index), min-content(cell-body(cell), bold, style.cell) + chrome)
    }
  }
  minimums.sum() + 0.75pt
}

#let summary-tables(style, titles, shares, sections, title-size: none, section-style: auto) = layout(region => {
  let inner = if section-style == auto { style } else { section-style }
  let chrome = 2 * style.padding.x + 0.75pt
  let widths = shares.zip(sections).map(((share, section)) => calc.max(share / 100 * (region.width - 0.75pt), section-minimum(section, inner) + chrome))
  shrink(calc.max(1, (widths.sum() + 0.75pt) / region.width), sheet-table(
    style,
    columns: widths,
    header: titles,
    header-size: title-size,
    rows: (sections.map(section => if type(section) == content { section } else {
      sheet-table(inner, columns: section.header.len(), proportional: true, header: section.header, aligns: section.aligns, rows: section.rows)
    }),),
  ))
})

#let notes-box(document, labels) = {
  v(1.12 * px(10) + px(10))
  css-box({
    v(1.12 * px(10))
    par(labels.notes)
    v(1.12 * px(10))
    text(size: px(9), style: "italic", par(plain(document.notes)))
    v(1.12 * px(9))
  })
}

#let bank-accounts(document, labels, style) = {
  empty-line(px(10), factor: 1)
  css-table(
    columns: 2,
    size: px(11),
    padding: style.padding,
    stripes: style.stripes,
    header: (table.cell(colspan: 2, fill: rgb("#f3f3f3"), strong(labels.bank-title)), labels.bank, labels.bank-number),
    header-rows: 2,
    rows: document.bank_accounts.map(account => (account.description, account.number)),
  )
  par(labels.bank-warning)
}

#let signature-image() = {
  let signature = sys.inputs.at("signature", default: none)
  if signature != none {
    grid(columns: (50%,), inset: (x: px(4), y: px(2)), align(right, image(signature, width: px(250))))
  }
}

#let tax-summary(document, titles, size, strong-weight, available, full: false, valign: horizon) = fitted-table(
  ((
    slot(piece(titles.first(), size, weight: strong-weight), ..document.taxes.map(tax => piece(tax.name + " " + percent-cell(tax) + " : " + number-format(tax.tax_amount), size, spaced: true)), align: center),
    slot(piece(titles.last(), size, weight: strong-weight), ..document.withholdings.map(tax => piece(tax.name + ": " + number-format(tax.tax_amount), size, spaced: true)), align: center),
  ),),
  (0.5, 0.5),
  available,
  full: full,
  valign: valign,
)
