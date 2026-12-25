use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}"),
        effects::this_can_block_an_additional_creature_this_turn,
        "{1}{G}: This creature can block an additional creature this turn.",
    )],
    ..oracle::ANURID_SWARMSNAPPER
};
