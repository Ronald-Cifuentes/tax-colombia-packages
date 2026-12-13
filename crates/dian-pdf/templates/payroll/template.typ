#import "/mpdf.typ": *
#import "/invoice/parts.typ": label-table, qr-image
#import "/payroll/header.typ": title

#let present(rows) = rows.filter(((label, value)) => value != none and value != "")

#let yes-no(value) = if value { "Sí" } else { "No" }

#let concept-rows(concepts, quantities) = concepts.map(concept => (
  plain(concept.concept),
  ..if quantities { (plain(concept.quantity),) },
  if concept.percentage != none { number-format(concept.percentage) + "%" } else { "" },
  number-format(concept.amount),
))

#let concept-table(concepts, quantities) = html-table(
  columns: if quantities { 4 } else { 3 },
  header: ("Concepto", ..if quantities { ("Cantidad",) }, "%", "Valor"),
  aligns: (left, right, right, right),
  rows: concept-rows(concepts, quantities),
)

#let employee-rows(document, payroll) = {
  let worker = payroll.worker
  let party = document.counterparty
  present((
    ("Empleado:", plain(party.name)),
    ("Tipo Documento:", worker.identification_type),
    ("Número Documento:", party.identification_number),
    ("Código:", worker.code),
    ("Dirección:", plain(party.address)),
    ("Lugar de trabajo:", party.municipality + " - " + party.department + " - " + party.country),
    ("Tipo de trabajador:", worker.worker_type),
    ("Subtipo de trabajador:", worker.worker_subtype),
    ("Tipo de contrato:", worker.contract_type),
    ("Salario:", number-format(worker.salary)),
    ("Salario integral:", yes-no(worker.integral_salary)),
    ("Pensión alto riesgo:", yes-no(worker.high_risk_pension)),
  ))
}

#let period-rows(payroll) = {
  let period = payroll.period
  let payment = payroll.payment
  present((
    ("Periodo de nómina:", period.payroll_period),
    ("Fecha de ingreso:", period.admission_date),
    ("Fecha de retiro:", period.retirement_date),
    ("Liquidación desde:", period.settlement_start_date),
    ("Liquidación hasta:", period.settlement_end_date),
    ("Tiempo laborado:", number-format(period.worked_time) + " días"),
    ..if payment != none {
      (
        ("Medio de pago:", payment.method),
        ("Banco:", payment.bank),
        ("Tipo de cuenta:", payment.account_type),
        ("Número de cuenta:", payment.account_number),
        ("Fechas de pago:", payment.dates.join(", ", default: none)),
      )
    },
  ))
}

#let body(view) = {
  let document = view.document
  let payroll = document.payroll
  par(title(document) + " No: " + document.prefix + document.number)
  rule()
  if document.head_note != none {
    html-table(columns: 1, header: (plain(document.head_note),), rows: ())
  }
  {
    set text(size: px(10))
    grid(
      columns: (30fr, 40fr, 30fr),
      inset: (x: px(4), y: px(2)),
      if payroll.worker != none { label-table(employee-rows(document, payroll)) },
      grid.cell(inset: (left: px(10), right: px(4), y: px(2)), label-table(period-rows(payroll))),
      align(right, qr-image(px(150))),
    )
  }
  empty-line(px(10) / 1.2)
  let adjustment = payroll.adjustment
  if adjustment != none {
    html-table(columns: 1, header: ([
      Nota de ajuste: #adjustment.note - Documento ajustado No. #adjustment.number - Fecha de generación: #adjustment.issue_date \
      CUNE: #adjustment.unique_code
    ],), rows: ())
    empty-line(px(10) / 1.2)
  }
  if payroll.worker != none {
    html-table(
      columns: (55fr, 45fr),
      header: ("Devengados", "Deducciones"),
      rows: ((concept-table(payroll.earnings, true), concept-table(payroll.deductions, false)),),
    )
    empty-line(px(10) / 1.2)
    html-table(
      columns: (1fr,) * if payroll.rounding != none { 4 } else { 3 },
      header: ("Total devengados", "Total deducciones", ..if payroll.rounding != none { ("Redondeo",) }, "Total a pagar"),
      aligns: (right, right, right, right),
      rows: ((
        number-format(payroll.earnings_total),
        number-format(payroll.deductions_total),
        ..if payroll.rounding != none { (number-format(payroll.rounding),) },
        number-format(payroll.net_total),
      ),),
    )
  }
  if document.notes != none {
    v(1.12 * px(10) + px(10))
    css-box({
      v(1.12 * px(10))
      par("NOTAS:")
      v(1.12 * px(10))
      text(size: px(9), style: "italic", par(plain(document.notes)))
      v(1.12 * px(9))
    })
  }
}
