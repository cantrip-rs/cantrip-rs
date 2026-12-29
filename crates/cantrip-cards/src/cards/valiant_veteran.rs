use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Other Soldiers you control get +1/+1" (CR 604.1, 613.4c): a static ability of this card for the other Soldiers its controller
    // controls; this card is not among them.
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Soldier) }>,
        plus_pt::<1, 1>,
        "Other Soldiers you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{3}{W}{W}").and(EXILE_THIS),
        effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Soldier) }>,
        "{3}{W}{W}, Exile this card from your graveyard: Put a +1/+1 counter on each Soldier you control.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::VALIANT_VETERAN
};
