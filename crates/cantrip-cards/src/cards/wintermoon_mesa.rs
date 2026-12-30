use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// "{2}, {T}, Sacrifice this land: Tap two target lands." (CR 701.26a): it taps the targets as it resolves, so it uses the stack.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}, {T}").and(SACRIFICE_THIS), effects::tap_targets, "{2}, {T}, Sacrifice this land: Tap two target lands.")
            .targets(&[targets::LAND, targets::LAND]),
    ],
    ..oracle::WINTERMOON_MESA
};
