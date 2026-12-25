use cantrip_api::*;
use cantrip_mechanics::explore;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::another_creature)),
        |g, item| explore(g, item.object),
        "{1}, Sacrifice another creature: This creature explores.",
    )],
    ..oracle::LEGION_VANGUARD
};
