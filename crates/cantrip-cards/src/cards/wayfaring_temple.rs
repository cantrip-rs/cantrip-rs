use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_mechanics::{lands, populate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_creatures_you_control,
        "Wayfaring Temple's power and toughness are each equal to the number of creatures you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        populate::populate,
        "Whenever this creature deals combat damage to a player, populate. (Create a token that's a copy of a creature token you control.)",
    )],
    ..oracle::WAYFARING_TEMPLE
};
