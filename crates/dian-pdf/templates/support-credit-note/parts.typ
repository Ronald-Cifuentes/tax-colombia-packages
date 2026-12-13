#import "/mpdf.typ": *
#import "/credit-note/parts.typ": *

#let adjustment-columns(accents) = ("#", "Código", if accents { "Descripción" } else { "Descripcion" }, "Cantidad", "UM", "Val. Unit", "IVA/IC", "Dcto", "Val. Item")

#let adjustment-body(view, cells, accents: false, aligned: false, supplier: false) = note-body(
  view,
  accents: accents,
  columns: adjustment-columns(accents),
  cells: cells,
  aligned: aligned,
  charges: false,
  supplier: supplier,
  check-digit: false,
)
