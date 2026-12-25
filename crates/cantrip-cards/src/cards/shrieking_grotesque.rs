use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_discards::<1>,
        "When this creature enters, if {B} was spent to cast it, target player discards a card.",
    )
    .targets(&[targets::PLAYER])
    .condition(spent::one::<{ Mana::B as u8 }>)],
    ..oracle::SHRIEKING_GROTESQUE
};
