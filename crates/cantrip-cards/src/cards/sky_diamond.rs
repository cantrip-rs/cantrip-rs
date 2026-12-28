use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This artifact enters tapped." (CR 614.1d) and "{T}: Add {U}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::SKY_DIAMOND
};
