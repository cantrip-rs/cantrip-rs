use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask(EventMask::ATTACKS.0 | EventMask::BLOCKS.0), triggers::this_attacks_or_blocks),
        effects::untap_targets,
        "Whenever this creature attacks or blocks, untap target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::MERFOLK_SKYSCOUT
};
