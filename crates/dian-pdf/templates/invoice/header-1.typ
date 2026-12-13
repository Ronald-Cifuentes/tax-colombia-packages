#import "/mpdf.typ": px
#import "/invoice/parts.typ": classic-header, spanish

#let header(view) = classic-header(
  view,
  spanish,
  widths: (18, 65, 17),
  shrink-factor: 1,
  reference-size: px(7),
  number-size: px(8),
  date-size: px(7),
  split-validation: false,
  name-size: px(9),
  lines-size: px(7),
  padding: 0.5,
  logo: (px(70), px(50)),
  closing-rule: px(1),
)
