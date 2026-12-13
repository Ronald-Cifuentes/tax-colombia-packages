#import "/mpdf.typ": *
#import "/invoice/parts.typ": boxed, logo-box

#let title(document) = if document.payroll != none and document.payroll.adjustment != none {
  "NOTA DE AJUSTE DEL DOCUMENTO SOPORTE DE PAGO DE NÓMINA ELECTRÓNICA"
} else {
  "DOCUMENTO SOPORTE DE PAGO DE NÓMINA ELECTRÓNICA"
}

#let reference(document) = {
  set align(center)
  set text(size: px(8), ..line-box(1.2))
  par(title(document))
  empty-line(px(8))
  par(boxed(document.prefix + document.number, px(14)))
  empty-line(px(8))
  par(boxed("Fecha Generación: " + document.date, px(11)))
  empty-line(px(8))
  par("Hora Generación: " + document.time)
}

#let employer(document) = {
  let company = document.issuer.company
  set align(center)
  {
    set text(size: px(14), ..line-box(1.2))
    par(plain(company.name))
  }
  set text(size: px(8), ..line-box(1.2))
  par("NIT: " + company.identification_number + if company.dv != none { "-" + company.dv } else { "" } + " - " + company.regime + " - Obligación: " + company.liabilities)
  par("REPRESENTACIÓN GRÁFICA DEL " + title(document))
  par(plain(company.address) + " - " + company.municipality + " - " + company.department + " - " + company.country + " Teléfono - " + plain(company.phone))
  par("E-mail: " + plain(company.email))
}

#let header(view) = grid(
  columns: (23fr, 60fr, 25fr),
  inset: (x: px(4), y: px(2)),
  reference(view.document),
  grid.cell(inset: (x: px(10), y: 0pt), employer(view.document)),
  align(right, logo-box()),
)
