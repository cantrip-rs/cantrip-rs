use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // "Sacrifice a creature" (CR 602.2b, 601.2h, 701.21a): a creature its controller controls, paid as it is activated - no mana, no tap.
        sacrifice(1, filters::creature),
        // "Draw cards equal to the sacrificed creature's power, then discard three cards": the power as it last existed (the ruling,
        // CR 608.2h), all the draws before the discard (CR 608.2c), three cards of its controller's choice or the whole of a
        // smaller hand (the ruling).
        effects::draw_sacrificed_creatures_power_then_discard::<3>,
        "Sacrifice a creature: Draw cards equal to the sacrificed creature's power, then discard three cards.",
    )],
    ..oracle::GREATER_GOOD
};
