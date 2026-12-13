#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *
#import "/support/parts.typ": support-cells

#let green = rgb(103, 237, 88)

#let pairs-width(rows, share) = {
  let widest(cells) = calc.max(0pt, ..cells.map(cell => measure(text(size: px(9), cell)).width))
  calc.max(widest(rows.map(row => row.first())) / share, widest(rows.map(row => row.last())) / (1 - share))
}

#let pairs-table(rows, share, width) = {
  set text(..line-box(1.2))
  grid(columns: (share * width, (1 - share) * width), align: left + horizon, ..rows.flatten())
}

#let information(document) = layout(region => {
  let party = document.counterparty
  let forms = document.payment_forms
  let first = forms.at(0, default: (form: "", method: "", duration_measure: none, due_date: none))
  let order = document.order_reference
  let export = document.export
  set text(size: px(9))
  let columns = (
    (
      rows: (
        ("Proveedor:", plain(party.name)),
        ("CC o NIT:", party.identification_number + "-"),
        ("Régimen:", party.regime),
        ("Obligación:", party.liabilities),
        ("Email:", plain(party.email)),
        ("Forma de Pago:", first.form),
      ),
      share: 0.4,
      inset: (left: px(4), right: px(4), y: px(2)),
    ),
    (
      rows: (
        ("Dirección:", plain(party.address)),
        ("Ciudad:", if party.colombian { party.municipality + " - " + party.country } else { party.municipality + " - " + party.department + " - " + party.country }),
        ("Teléfono:", plain(party.phone)),
        ("Medios de Pago:", forms.map(form => [#form.method]).join(linebreak())),
      ),
      share: 0.5,
      inset: (left: px(9), right: px(4), y: px(2)),
    ),
    (
      rows: (
        ..if order != none and order.id != none { (("Número Pedido:", order.id),) },
        ..if order != none and order.issue_date != none { (("Fecha Pedido:", order.issue_date),) },
        ..if export != none {
          (
            ("Terminos de Entrega:", plain(export.loss_risk_responsibility_code) + " - " + plain(export.loss_risk)),
            ("T.R.M:", if export.declared_exchange_rate != none { number-format(export.declared_exchange_rate) } else { "0.00" }),
            ("Destino", plain(export.destination)),
            ("Tipo Moneda:", plain(export.currency)),
          )
        },
        ("Plazo Para Pagar:", plain(plain(first.duration_measure) + " Dias")),
        ("Fecha Vencimiento:", plain(first.due_date)),
      ),
      share: 0.5,
      inset: (left: px(4), right: px(4), y: px(2)),
    ),
  )
  let naturals = columns.map(column => pairs-width(column.rows, column.share))
  let shares = (45, 35, 25)
  let total = calc.min(region.width, calc.max(..columns.zip(naturals, shares).map(((column, natural, share)) => (natural + column.inset.left + column.inset.right) * 105 / share)))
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

#let body(view) = {
  let document = view.document
  let totals = document.totals
  let sum = sums(document)
  let resolution = document.resolution
  v(0.83 * px(10))
  block(width: 100%, height: px(3), fill: rule-gray)
  v(0.83 * px(10))
  if document.head_note != none {
    html-table(columns: 1, header: (plain(document.head_note),), rows: ())
  }
  information(document)
  empty-line(px(10), factor: 1)
  health-section(document, true)
  css-table(
    columns: 10,
    header: ("#", "Código", "Descripción", "Cantidad", "UM", "Val. Unit", "IVA/IC", "Dcto", "%", "Val. Item"),
    header-fill: green,
    proportional: true,
    aligns: (left, left, left) + (right,) * 7,
    rows: document.lines.enumerate().map(((index, line)) => support-cells(line, index + 1, "unit")),
  )
  empty-line(px(10), factor: 1)
  css-table(
    columns: (30fr, 33fr, 34fr),
    header: (table.cell(stroke: none, ""), "Impuestos - Retenciones", "Totales"),
    rows: ((
      align(center, {
        text(size: px(7), weight: "bold", par(("Resolución de Facturación Electrónica", "Nro. " + resolution.number + " de " + resolution.date, "Prefijo: " + resolution.prefix + ", Rango " + resolution.from + " Al " + resolution.to, "Vigencia Desde: " + resolution.valid_from + " Hasta: " + resolution.valid_to).join(linebreak())))
        qr(px(180))
      }),
      css-table(columns: 4, proportional: true, header: ("Tipo", "Base", "Porcentaje", "Valor"), header-fill: green, aligns: (left, right, right, right), rows: tax-rows(document.taxes + document.withholdings)),
      css-table(columns: 2, proportional: true, header: ("Concepto", "Valor"), header-fill: green, aligns: (left, right), rows: (
        ("Nro Lineas:", str(document.lines.len())),
        ("Base:", number-format(totals.line_extension_amount)),
        ("Impuestos:", number-format(sum.taxes)),
        ("Retenciones:", number-format(sum.withholdings)),
        ("Descuentos:", number-format(totals.allowance_total_amount)),
        ("Total Factura:", number-format(gross-total(document).amount)),
      )),
    ),),
  )
  v(-px(25) + 2 * 1.12 * 12pt + 1.12 * px(10))
  par("PRECIO EN LETRAS SON: " + view.words.due + " M/CTE*********.")
  if document.notes != none {
    v(1.12 * px(10))
    css-box({
      v(1.12 * px(10))
      par("OBSERVACIONES:")
      v(1.12 * px(10))
      justified-notes(document)
      v(1.12 * px(9))
    })
  }
  block(above: px(20), height: px(120), width: 100%, if document.payment_confirmation {
    par(text(style: "italic", "INFORME EL PAGO AL TELEFONO " + document.issuer.company.phone + " o al e-mail " + document.issuer.company.email))
    par[FIRMA ACEPTACIÓN:]
    par[CC:]
    par[FECHA:]
  })
}
