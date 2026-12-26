use cantrip_api::*;
use cantrip_mechanics::lands::{enters_tapped_unless_you_control, sub};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This land enters tapped unless you control an Island." "{T}: Add {U}." "{2}{U}{U}, {T}: Scry 2."
pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control::<{ sub(Subtype::Island) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(cost("{2}{U}{U}, {T}"), effects::scry_two, "{2}{U}{U}, {T}: Scry 2."),
    ],
    ..oracle::CASTLE_VANTRESS
};
