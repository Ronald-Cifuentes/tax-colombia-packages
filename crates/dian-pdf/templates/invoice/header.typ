#import "/mpdf.typ": px
#import "/invoice/parts.typ": classic-header, spanish

#let header(view) = classic-header(
  view,
  spanish,
  widths: (18, 65, 20),
  shrink-factor: 1.0309,
  number-size: px(10),
  date-size: px(8),
  split-validation: false,
  logo: (px(136), px(60)),
  closing-rule: true,
)
