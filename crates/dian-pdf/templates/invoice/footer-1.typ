#import "/mpdf.typ": px
#import "/invoice/parts.typ": classic-footer, spanish

#let footer(view) = classic-footer(view, spanish, size: px(7), below: px(2), extra: (
  "Modo de operación: Software Propio - by FACTURADOR",
  "La presente Factura Electrónica de Venta, es un título valor de acuerdo con lo establecido en el Código de Comercio y en especial en los artículos 621,772 y 774. El Decreto 2242 del 24 de noviembre de 2015 y el Decreto Único 1074 de mayo de 2015. El presente título valor se asimila en todos sus efectos a una letra de cambio Art. 779 del Código de Comercio. Con esta el Comprador declara haber recibido real y materialmente las mercancías o prestación de servicios descritos en este título valor.",
))
