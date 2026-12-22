use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{1}{B}").and(sacrifice(1, targets::filters::artifact_or_creature)),
        |g, item| effects::draw(g, item, 1),
        "{1}{B}, Sacrifice an artifact or creature: Draw a card.",
    ),
    ],
    ..oracle::DOCKSIDE_CHEF
};
