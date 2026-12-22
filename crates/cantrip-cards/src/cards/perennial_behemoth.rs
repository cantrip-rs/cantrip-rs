use cantrip_api::*;
use cantrip_mechanics::unearth;
use cantrip_oracle as oracle;

/// "You may play lands from your graveyard." (CR 305.1): the permission is a play rule of the Behemoth's controller, so a land
/// card in that graveyard may be played as a land drop (CR 305.2) while the Behemoth is on the battlefield.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LandsFromGraveyard],
    abilities: &[unearth::ability(mana("{G}{G}"), "Unearth {G}{G}")],
    delayed: &[unearth::EXILE],
    ..oracle::PERENNIAL_BEHEMOTH
};
