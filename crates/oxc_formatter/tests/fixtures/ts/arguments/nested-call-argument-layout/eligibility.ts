multiple(inner(), second)
spread(...inner())
dynamic(import("module-name"))
import(inner({ one: 1, two: 2, three: 3, four: 4 }))
define(nested({ one: 1, two: 2, three: 3, four: 4 }))
calleeComment/* misleading ( */(nested({ one: 1, two: 2, three: 3, four: 4 }))
typeComment<T>/* misleading ( */(nested<U>({ one: 1, two: 2, three: 3, four: 4 }))

boundaryAfter(/* comment */ nested({ one: 1, two: 2, three: 3 }))
boundaryBefore(nested({ one: 1, two: 2, three: 3 }) /* comment */)
boundaryLine(// comment
  nested({ one: 1, two: 2, three: 3 }))
extra((nested({ one: 1, two: 2, three: 3 })))

blank(

  nested({ one: 1, two: 2, three: 3 })
)
mixed(
  nested({ one: 1, two: 2, three: 3 }))

owned(nested({
  // line comment owned by the nested expression
  one: 1,
  two: 2 /* block comment */,
  three: 3
}))

// oxfmt-ignore
suppressedOuter(nested({one: 1,two: 2,three: 3}))

suppressedNested(
  // prettier-ignore
  nested({one: 1,two: 2,three: 3})
)

cast(inner({ one: 1, two: 2, three: 3 }) as Result)
satisfies(inner({ one: 1, two: 2, three: 3 }) satisfies Result)
assertion(<Result>inner({ one: 1, two: 2, three: 3 }))
