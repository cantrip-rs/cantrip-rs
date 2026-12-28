use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This artifact enters tapped." (CR 614.1d) and "{T}: Add {B}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::B), "{T}: Add {B}.")],
    ..oracle::CHARCOAL_DIAMOND
};
