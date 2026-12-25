use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_DIES;
use cantrip_oracle as oracle;

/// "Whenever a creature you control dies, ..." - a leaves-the-battlefield trigger that looks back in time (CR 603.6c,
/// 603.10a): once for each creature that died, this enchantment leaving with them included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_DIES,
        effects::each_opponent_sacrifices_creatures::<1>,
        "Whenever a creature you control dies, each opponent sacrifices a creature of their choice.",
    )],
    ..oracle::DICTATE_OF_EREBOS
};
