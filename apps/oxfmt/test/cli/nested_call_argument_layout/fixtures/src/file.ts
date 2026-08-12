expect(
  Predicate.Struct({ odd: hole<Predicate.Predicate<number>>(), true: hole<Predicate.Refinement<boolean, true>>() })
)
