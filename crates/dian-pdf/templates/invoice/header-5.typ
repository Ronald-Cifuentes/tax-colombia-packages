#import "/mpdf.typ": *
#import "/invoice/parts.typ": *

#let header(view) = {
  let document = view.document
  let issuer = document.issuer
  let company = issuer.company
  let labels = spanish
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
      paragraph(px(11), labels.invoice, bold: true)
      paragraph(px(11), document.prefix + " - " + document.number, bold: true)
      empty-line(px(8))
      par(labels.validation-date + document.date)
      par(labels.validation-time + document.time)
    },
    grid.cell(inset: (x: px(10), y: 0pt), align(center, {
      paragraph(px(14), plain(company.name), bold: true)
      if issuer.establishment.name not in (none, "Oficina Principal") {
        paragraph(px(14), plain(issuer.establishment.name), bold: true)
      }
      paragraph(px(12), "NIT: " + company.identification_number + "-" + plain(company.dv), bold: true)
      paragraph(px(10), company.regime)
      {
        set text(size: px(11), ..line-box(1.2))
        let parts = ()
        if issuer.ica_rate != none and issuer.ica_rate != "100" { parts.push(labels.ica + issuer.ica_rate + "‰") }
        if issuer.ica_rate != none and issuer.economic_activity != none { parts.push("-") }
        if issuer.economic_activity != none { parts.push(labels.activity + issuer.economic_activity) }
        let zone = issuer.special_economic_zone
        if zone != none {
          let (year, society) = zone-years(zone)
          parts.push(labels.zone-year + year + labels.zone-society + society)
        }
        let establishment = issuer.establishment
        let place = if establishment.municipality != none { (establishment.municipality, establishment.department) } else { (company.municipality, company.department) }
        parts.push("\n" + if establishment.address != none { establishment.address } else { company.address } + " - " + place.first() + " - " + place.last() + " - " + company.country + "\n")
        parts.push(labels.phone + if establishment.phone != none { establishment.phone } else { company.phone } + "\n")
        parts.push(labels.mail + issuer-email(issuer) + " \n")
        if zone != none { parts.push(labels.zone-warning) }
        flow-lines(parts)
      }
      text(size: sheet(view).company-lines, ..line-box(1.2), par(labels.representation))
    })),
    align(right, {
      empty-line(px(10))
      logo-box(width: px(200), height: px(100))
    }),
  ))
}
