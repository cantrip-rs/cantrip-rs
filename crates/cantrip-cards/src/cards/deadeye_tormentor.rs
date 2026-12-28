use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(
        effects::target_player_discards::<1>,
        "Raid \u{2014} When this creature enters, if you attacked this turn, target opponent discards a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::DEADEYE_TORMENTOR
};
