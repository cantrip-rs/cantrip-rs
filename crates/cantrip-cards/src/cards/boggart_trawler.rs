use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Boggart Bog: "As this land enters, you may pay 3 life. If you don't, it enters tapped." (CR 614.1d) and "{T}: Add {B}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::B), "{T}: Add {B}.")],
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    ..oracle::BOGGART_BOG
};

/// "When this creature enters, exile target player's graveyard." (CR 115.1d, 406.2): any player, its own controller included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::exile_first_target_players_graveyard, "When this creature enters, exile target player's graveyard.")
        .targets(&[targets::PLAYER])],
    back: Some(&BACK),
    ..oracle::BOGGART_TRAWLER
};
