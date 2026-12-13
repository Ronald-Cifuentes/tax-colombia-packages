#import "/mpdf.typ": *
#import "/payroll/header.typ": title

#let footer(view) = {
  let document = view.document
  let provider = if document.payroll != none { document.payroll.software_provider } else { (name: "", identification_number: "", software: "") }
  rule(below: px(4))
  v(px(3))
  block(width: 100%, align(center, {
    set text(size: px(10) * 0.65, ..line-box(1.4))
    par(title(document) + " No: " + document.prefix + document.number + " - Fecha y Hora de Generación: " + document.date + " - " + document.time)
    par("CUNE: " + document.unique_code)
    par("Proveedor tecnológico: " + plain(provider.name) + " - NIT: " + plain(provider.identification_number) + " - Software: " + plain(provider.software))
    if document.foot_note != none {
      v(px(3))
      par(plain(document.foot_note))
    }
  }))
}
