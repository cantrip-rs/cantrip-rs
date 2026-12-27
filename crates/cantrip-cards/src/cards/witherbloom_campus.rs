use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d). "{T}: Add {B} or {G}." (CR 605.1a): a mana ability whose colour is chosen as it is
/// activated (CR 106.1). "{4}, {T}: Scry 1." (CR 602.2, 701.22a): the cost taps the land and pays four mana.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Green]), "{T}: Add {B} or {G}."),
        ability(cost("{4}").and(TAP), effects::scry_one, "{4}, {T}: Scry 1."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::WITHERBLOOM_CAMPUS
};
