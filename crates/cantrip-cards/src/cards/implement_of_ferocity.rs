use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{G}").and(SACRIFICE_THIS),
            effects::plus_one_counter_on_target,
            "{G}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE])
        .sorcery_speed(),
        triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this artifact is put into a graveyard from the battlefield, draw a card."),
    ],
    ..oracle::IMPLEMENT_OF_FEROCITY
};
