#import "/mpdf.typ": *
#import "/credit-note/parts.typ": natural-image

#let lines(parts, size) = {
  let rows = parts.join(" ").split("\n").map(plain)
  while rows.len() > 0 and rows.last() == "" {
    rows = rows.slice(0, -1)
  }
  for row in rows {
    if row == "" { empty-line(size) } else { par(row) }
  }
}

#let header(view) = {
  let document = view.document
  let issuer = document.issuer
  let company = issuer.company
  let establishment = issuer.establishment
  let paragraph(size, body, bold: false) = text(size: size, weight: if bold { "bold" } else { "regular" }, ..line-box(1.2), par(body))
  shrink(1.0811, grid(
    columns: (23fr, 60fr, 25fr),
    inset: (x: px(4), y: px(2)),
    {
      set align(center)
      set text(size: px(8), ..line-box(1.2))
      empty-line(px(8))
      empty-line(px(8))
      empty-line(px(8))
      paragraph(px(11), "DOCUMENTO SOPORTE A NO OBLIGADOS No.", bold: true)
      paragraph(px(11), document.prefix + " - " + document.number, bold: true)
      empty-line(px(8))
      par("Fecha Validación DIAN: " + document.date)
      par("Hora Validación DIAN: " + document.time)
    },
    grid.cell(inset: (x: px(10), y: 0pt), align(center, {
      paragraph(px(14), plain(company.name), bold: true)
      if establishment.name not in (none, "Oficina Principal") {
        paragraph(px(14), plain(establishment.name), bold: true)
      }
      paragraph(px(12), "NIT: " + company.identification_number + "-" + plain(company.dv), bold: true)
      paragraph(px(10), company.regime)
      {
        set text(size: px(11), ..line-box(1.2))
        let parts = ()
        if issuer.ica_rate != none and issuer.ica_rate != "100" { parts.push("TARIFA ICA: " + issuer.ica_rate + "‰") }
        if issuer.ica_rate != none and issuer.economic_activity != none { parts.push("-") }
        if issuer.economic_activity != none { parts.push("ACTIVIDAD ECONOMICA: " + issuer.economic_activity) }
        let zone = issuer.special_economic_zone
        if zone != none {
          let dash = zone.position("-")
          let year = if dash == none { "" } else { zone.slice(0, dash) }
          let society = zone.slice(calc.min(zone.len(), if dash == none { 1 } else { dash + 1 }))
          parts.push("Regimen ZESE Año: " + year + " Constitución Sociedad Año: " + society)
        }
        let place = if establishment.municipality != none { (establishment.municipality, establishment.department) } else { (company.municipality, company.department) }
        parts.push("\n" + if establishment.address != none { establishment.address } else { company.address } + " - " + place.first() + " - " + place.last() + " - " + company.country + "\n")
        parts.push("Teléfono - " + if establishment.phone != none { establishment.phone } else { company.phone } + "\n")
        parts.push("E-mail: " + if establishment.email != none { establishment.email } else { company.email } + " \n")
        if zone != none { parts.push("FAVOR ABSTENERSE DE PRACTICAR RETENCION EN LA FUENTE REGIMEN ESPECIAL DECRETO 2112 DE 2019") }
        lines(parts, px(11))
      }
      paragraph(px(8), "REPRESENTACION GRAFICA DEL DOCUMENTO SOPORTE A NO OBLIGADOS")
    })),
    align(right, {
      empty-line(px(8))
      let source = sys.inputs.at("logo", default: none)
      if source != none {
        box(width: px(150), height: px(70), align(right + horizon, natural-image(source, px(150), px(70))))
      }
    }),
  ))
}
