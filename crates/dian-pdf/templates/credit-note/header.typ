#import "/mpdf.typ": *
#import "/credit-note/parts.typ": note-header

#let header(view) = note-header(
  view,
  text(size: px(11), weight: "bold", par[NOTA CREDITO DE LA FACTURA ELECTRONICA DE VENTA No]),
  "Fecha Emision: ",
  "REPRESENTACION GRAFICA DE NOTA CREDITO ELECTRONICA",
)
