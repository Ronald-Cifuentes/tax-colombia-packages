#import "/mpdf.typ": *
#import "/credit-note/parts.typ": note-header

#let header(view) = note-header(
  view,
  text(size: px(11), weight: "bold", par[NOTA DE AJUSTE DEL DOCUMENTO SOPORTE A NO OBLIGADOS A FACTURAR No]),
  "Fecha Emision: ",
  "REPRESENTACION GRAFICA DE NOTA CREDITO DE DOCUMENTO SOPORTE ELECTRONICO A NO OBLIGADOS",
  accents: false,
  logo-fit: (px(136), px(60)),
)
