use cantrip_api::*;
use cantrip_mechanics::{channel, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}").and(TAP),
        effects::scry_then_draw::<1>,
        "{5}, {T}: Scry 1, then draw a card. This ability costs {1} less to activate for each legendary creature you control.",
    )
    .cost_change(channel::cheaper_per_legendary_creature)],
    ..oracle::MIRROR_OF_GALADRIEL
};
