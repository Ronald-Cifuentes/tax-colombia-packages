#import "/mpdf.typ": document-page
#let view = json(sys.inputs.view)
#import view.layout.header: header
#import view.layout.footer: footer
#import view.layout.body: body
#show: document-page.with(view, header, footer)
#body(view)
