use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d, 614.12: a replacement effect on its own entering), "When this land enters, exile target
/// player's graveyard." (CR 115.1d, 406.2): any player, its own controller included. And "{T}: Add {B}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::exile_first_target_players_graveyard, "When this land enters, exile target player's graveyard.")
            .targets(&[targets::PLAYER]),
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
    ],
    ..oracle::BOJUKA_BOG
};
