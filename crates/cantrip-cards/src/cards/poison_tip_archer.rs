use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature dies, each opponent loses 1 life." Any player's creature, tokens too, looked back on
/// (CR 603.10a), so a creature dying in the same event as the Archer triggers it too (the ruling); one trigger for each.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_DIES,
        effects::each_opponent_loses_1_life,
        "Whenever another creature dies, each opponent loses 1 life.",
    )],
    ..oracle::POISON_TIP_ARCHER
};
