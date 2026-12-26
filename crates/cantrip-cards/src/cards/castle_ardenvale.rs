use cantrip_api::*;
use cantrip_mechanics::lands::{enters_tapped_unless_you_control, sub};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "This land enters tapped unless you control a Plains." "{T}: Add {W}."
pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control::<{ sub(Subtype::Plains) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(cost("{2}{W}{W}, {T}"), tokens::create_humans::<1>, "{2}{W}{W}, {T}: Create a 1/1 white Human creature token."),
    ],
    ..oracle::CASTLE_ARDENVALE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
