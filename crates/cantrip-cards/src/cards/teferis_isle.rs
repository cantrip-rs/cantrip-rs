use cantrip_api::*;
use cantrip_mechanics::mana::enters_tapped;
use cantrip_oracle as oracle;

/// "Teferi's Isle enters tapped." (CR 614.1d) and "{T}: Add {U}{U}." (CR 605.1a). Phasing is the core's, read from the JSON
/// (CR 702.26), as the untap step phases it in and out.
pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped),
    abilities: &[mana_ability(TAP, add_n(Mana::U, 2), "{T}: Add {U}{U}.")],
    ..oracle::TEFERIS_ISLE
};
