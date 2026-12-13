#let ascent = 1901 / 2048
#let descent = 483 / 2048
#let border-gray = rgb(222, 226, 230)
#let stripe-gray = rgb(248, 249, 250)
#let rule-gray = rgb("#888888")

#let px(value) = value * 0.75pt

#let line-box(factor) = {
  let leading = (factor - ascent - descent) / 2
  (top-edge: (ascent + leading) * 1em, bottom-edge: -(descent + leading) * 1em)
}

#let plain(value) = if value == none { "" } else { str(value).replace(regex("\s+"), " ").trim() }

#let dec(value) = if value == none { decimal("0") } else if type(value) == decimal { value } else { decimal(str(value)) }

#let number-format(value, decimals: 2) = {
  let rounded = calc.round(dec(value), digits: decimals)
  let digits = str(calc.abs(rounded)).split(".")
  let whole = digits.first()
  let fraction = digits.at(1, default: "")
  let groups = ()
  while whole.len() > 3 {
    groups.insert(0, whole.slice(whole.len() - 3))
    whole = whole.slice(0, whole.len() - 3)
  }
  groups.insert(0, whole)
  let sign = if rounded < 0 { "-" } else { "" }
  let decimals-part = if decimals > 0 { "." + fraction + "0" * (decimals - fraction.len()) } else { "" }
  sign + groups.join(",") + decimals-part
}

#let shrink(factor, body) = scale(100% / factor, origin: top + left, reflow: true, body)

#let rule(above: 0.83em, below: 0.83em) = block(
  above: above,
  below: below,
  width: 100%,
  height: 0.2mm,
  align(horizon, line(length: 100%, stroke: 0.2mm + rule-gray)),
)

#let empty-line(size, factor: 1.2) = v(factor * size)

#let css-box(border: px(1), color: rgb("#808080"), padding: px(10), body) = block(
  width: 100%,
  stroke: border + color,
  inset: padding + border,
  outset: -border / 2,
  body,
)

#let cell-body(cell) = if type(cell) == content and cell.func() == table.cell { cell.body } else { cell }

#let styled(body, bold, size) = text(size: size, weight: if bold { "bold" } else { "regular" }, body)

#let min-content(body, bold, size) = if type(body) == str {
  calc.max(0pt, ..body.split(" ").map(word => measure(styled(word, bold, size)).width))
} else {
  measure(styled(body, bold, size), width: 0pt).width
}

#let auto-widths(count, rows, total, chrome, size, proportional) = {
  let maxes = range(count).map(_ => chrome)
  let mins = range(count).map(_ => chrome)
  for (row, bold) in rows {
    for (index, cell) in row.enumerate() {
      let body = cell-body(cell)
      maxes.at(index) = calc.max(maxes.at(index), measure(styled(body, bold, size)).width + chrome)
      mins.at(index) = calc.max(mins.at(index), min-content(body, bold, size) + chrome)
    }
  }
  let flexible = range(count).map(index => maxes.at(index) - mins.at(index))
  let base = if maxes.sum() <= total { maxes } else { mins }
  let weights = if flexible.sum() > 0pt and not proportional { flexible } else { base }
  range(count).map(index => base.at(index) + (total - base.sum()) * (weights.at(index) / weights.sum()))
}

#let html-table(columns: 1, header: (), header-rows: 1, rows: (), size: px(8), aligns: (), width: 100%, proportional: false) = layout(region => {
  set text(size: size, ..line-box(1.2))
  let stroke = 0.75pt + border-gray
  let heading = if header.len() > 0 { header-rows } else { 0 }
  let total = (if type(width) == ratio { width * region.width } else { width }) - stroke.thickness
  let chrome = 2 * px(4) + stroke.thickness
  let widths = if type(columns) == int {
    let measured = if heading == 1 { ((header, true),) } else { () } + rows.map(row => (row, false))
    auto-widths(columns, measured, total, chrome, size, proportional)
  } else { columns }
  show table.cell: it => if it.y < heading { strong(it) } else { it }
  pad(x: stroke.thickness / 2, y: stroke.thickness / 2, table(
    columns: widths,
    inset: (x: px(4) + stroke.thickness / 2, y: px(6) + stroke.thickness / 2),
    stroke: stroke,
    align: (column, row) => if row < heading { center + top } else { aligns.at(column, default: left) + top },
    fill: (column, row) => if row >= heading and calc.even(row - heading) { stripe-gray },
    ..if heading > 0 { (table.header(..header),) },
    ..rows.flatten(),
  ))
})

#let ligature-pattern = regex("ff[il]|f[fil]")

#let ligature(it) = (ffi: "\u{fb03}", ffl: "\u{fb04}", ff: "\u{fb00}", fi: "\u{fb01}", fl: "\u{fb02}").at(it.text)

#let document-page(view, header, footer, body) = {
  let geometry = view.layout.page
  let width = (geometry.width - geometry.left - geometry.right) * 1mm
  set page(
    width: geometry.width * 1mm,
    height: geometry.height * 1mm,
    margin: (top: geometry.top * 1mm, right: geometry.right * 1mm, bottom: geometry.bottom * 1mm, left: geometry.left * 1mm),
    background: {
      set text(font: "DejaVu Sans", size: px(10), lang: "es", kerning: false, ligatures: false, hyphenate: false, overhang: false)
      set par(leading: 0pt, spacing: 0pt)
      set block(spacing: 0pt)
      show ligature-pattern: ligature
      place(top + left, dx: geometry.left * 1mm, dy: geometry.header * 1mm, block(width: width, header(view)))
      place(bottom + left, dx: geometry.left * 1mm, dy: -geometry.footer * 1mm, block(width: width, footer(view)))
    },
  )
  set text(font: "DejaVu Sans", size: px(10), lang: "es", kerning: false, ligatures: false, hyphenate: false, overhang: false, ..line-box(1))
  set par(leading: 0pt, spacing: 0pt)
  set block(spacing: 0pt)
  set smartquote(enabled: false)
  show ligature-pattern: ligature
  body
}

#let column-extents(count, groups, chrome) = {
  let maxes = range(count).map(_ => chrome)
  let mins = range(count).map(_ => chrome)
  for (row, bold, size) in groups {
    for (index, cell) in row.enumerate() {
      let body = cell-body(cell)
      maxes.at(index) = calc.max(maxes.at(index), measure(styled(body, bold, size)).width + chrome)
      mins.at(index) = calc.max(mins.at(index), min-content(body, bold, size) + chrome)
    }
  }
  (maxes, mins)
}

#let shared-widths(extents, total, proportional) = {
  let (maxes, mins) = extents
  let flexible = maxes.zip(mins).map(((maximum, minimum)) => maximum - minimum)
  let base = if maxes.sum() <= total { maxes } else { mins }
  let weights = if flexible.sum() > 0pt and not proportional { flexible } else { base }
  base.zip(weights).map(((width, weight)) => width + (total - base.sum()) * (weight / weights.sum()))
}

#let css-table(columns: 1, header: (), header-rows: 1, rows: (), size: px(8), header-size: none, padding: (x: px(4), y: px(6)), stripes: true, header-fill: none, aligns: (), width: 100%, proportional: false) = layout(region => {
  let stroke = 0.75pt + border-gray
  let heading = if header.len() > 0 { header-rows } else { 0 }
  let title-size = if header-size == none { size } else { header-size }
  let total = (if type(width) == ratio { width * region.width } else { width }) - stroke.thickness
  let widths = if type(columns) == int {
    let groups = if heading == 1 { ((header, true, title-size),) } else { () } + rows.map(row => (row, false, size))
    shared-widths(column-extents(columns, groups, 2 * padding.x + stroke.thickness), total, proportional)
  } else { columns }
  set text(size: size, ..line-box(1.2))
  pad(x: stroke.thickness / 2, y: stroke.thickness / 2, table(
    columns: widths,
    inset: (x: padding.x + stroke.thickness / 2, y: padding.y + stroke.thickness / 2),
    stroke: stroke,
    align: (column, row) => if row < heading { center + top } else { aligns.at(column, default: left) + top },
    fill: (column, row) => if row < heading { header-fill } else if stripes and calc.even(row - heading) { stripe-gray },
    ..if heading > 0 { (table.header(..header.map(cell => if type(cell) == content and cell.func() == table.cell { cell } else { strong(text(size: title-size, cell)) })),) },
    ..rows.flatten(),
  ))
})
