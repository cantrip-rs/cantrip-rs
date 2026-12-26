use cantrip_api::*;
use cantrip_mechanics::{mana, triggers};
use cantrip_oracle as oracle;

/// "This land enters tapped" (CR 614.1d): the shared tapped entry. "{T}: Add {C}" is printed on it, a land with no land type
/// having no intrinsic mana ability (CR 305.6). Exalted (CR 702.83) is the shared trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}."), triggers::EXALTED],
    enters: Some(mana::enters_tapped),
    ..oracle::CATHEDRAL_OF_WAR
};
