expect(Predicate.Struct({
  odd: hole<Predicate.Predicate<number>>(),
  true: hole<Predicate.Refinement<boolean, true>>()
}))

assert(
  Schema.Struct({
    id: Schema.Number,
    profile: Schema.Struct({
      name: Schema.String
    })
  })
)

validate(Validator.object({ id: Validator.number(), tags: Validator.array(Validator.string()) }))
flat(inner())
optionalOuter?.(Nested.build({ one: 1, two: 2, three: 3, four: 4 }))
outer(optionalNested?.({ one: 1, two: 2, three: 3, four: 4 }))
new Outer(Factory.create({ one: 1, two: 2, three: 3, four: 4 }))
outer(new Factory({ one: 1, two: 2, three: 3, four: 4 }))
service.method(Factory.create({ one: 1, two: 2, three: 3, four: 4 })).next()
outer<middle>(inner<value>({ one: 1, two: 2, three: 3, four: 4 }))
first(second(third({ one: 1, two: 2, three: 3, four: 4 })))
outer(inner({ one: 1, two: 2, three: 3, four: 4 })!)
recursive(middle(inner({ one: 1, two: 2, three: 3, four: 4, five: 5, six: 6 })))
