#import "/credit-note/parts.typ": labeled-footer
#import "/event/header.typ": colons, event-number

#let footer(view) = labeled-footer(
  view,
  "Comprobante de Evento No: ",
  "CUDE: ",
  number: event-number(view.document),
  date: colons(view.document.date),
)
