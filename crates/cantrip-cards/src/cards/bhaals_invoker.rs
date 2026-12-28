use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{8}"),
        effects::damage_each_opponent_n::<4>,
        "Scorching Ray \u{2014} {8}: This creature deals 4 damage to each opponent.",
    )],
    ..oracle::BHAALS_INVOKER
};
