use cantrip_api::*;
use cantrip_mechanics::{effects, mana, raid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[raid::enters(
        effects::target_player_discards::<1>,
        "Raid \u{2014} When this creature enters, if you attacked this turn, target opponent discards a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::MARDU_SKULLHUNTER
};
