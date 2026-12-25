use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_skips_their_next_combat_phase,
        "When this creature enters, if {W} was spent to cast it, target player skips their next combat phase.",
    )
    .targets(&[targets::PLAYER])
    .condition(spent::one::<{ Mana::W as u8 }>)],
    ..oracle::REVENANT_PATRIARCH
};
