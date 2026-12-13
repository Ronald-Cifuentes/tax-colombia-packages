#import "/mpdf.typ": *
#import "/credit-note/parts.typ": note-header

#let header(view) = note-header(
  view,
  {
    text(size: px(11), par[NOTA DEBITO DE LA FACTURA])
    text(size: px(10), par[ELECTRONICA DE VENTA No])
  },
  "Fecha Emisión: ",
  "REPRESENTACION GRAFICA DE NOTA DEBITO ELECTRONICA",
  padded: false,
)
