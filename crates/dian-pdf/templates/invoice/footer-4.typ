#import "/mpdf.typ": *
#import "/invoice/parts.typ": natural-image

#let footer(view) = {
  let document = view.document
  let sale = document.kind == "invoice"
  let provider = sys.inputs.at("provider-logo", default: none)
  block(above: 0.83 * px(10), below: 0.83 * px(10), width: 100%, height: px(2), fill: rule-gray)
  set text(size: px(8), ..line-box(1.2))
  grid(
    columns: (25%, 75%),
    align: center + horizon,
    {
      if provider != none {
        box(width: px(70), height: px(35), align(center + horizon, natural-image(provider, px(70), px(35))))
      }
      par("Modo de operación: Software Propio generada con Software APIDIAN")
    },
    {
      par((if sale { "CUFE: " } else { "CUDE: " }) + document.unique_code)
      par((if sale { "Factura Electronica de Venta No: " } else { "Factura Electronica de Contingencia No: " }) + document.prefix + " - " + document.number + " - Fecha y Hora de Generación: " + document.date + " - " + document.time)
      text(size: px(7), par("La presente Factura Electrónica de Venta, es un título valor de acuerdo con lo establecido en el Código de Comercio y en especial en los artículos 621,772 y 774. El Decreto 2242 del 24 de noviembre de 2015 y el Decreto Único 1074 de mayo de 2015. El presente título valor se asimila en todos sus efectos a una letra de cambio Art. 779 del Código de Comercio. Con esta el Comprador declara haber recibido real y materialmente las mercancías o prestación de servicios descritos en este título valor."))
      if document.foot_note != none {
        par(plain(document.foot_note))
      }
    },
  )
}
