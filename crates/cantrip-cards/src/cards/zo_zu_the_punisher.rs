use cantrip_api::*;
use cantrip_mechanics::{effects::ping_subject_controller, triggers::a_land_enters};
use cantrip_oracle as oracle;

/// "Whenever a land enters, Zo-Zu deals 2 damage to that land's controller" (CR 603.1, 120.3): the land is the trigger's subject,
/// so the damage goes to the player who controls it as the ability resolves, or who last controlled it if it has left (CR 608.2h),
/// whoever played it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_land_enters),
        ping_subject_controller::<2>,
        "Whenever a land enters, Zo-Zu deals 2 damage to that land's controller.",
    )],
    ..oracle::ZO_ZU_THE_PUNISHER
};
