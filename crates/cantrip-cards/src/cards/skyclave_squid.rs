use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, this creature can attack this turn as though it didn't have defender." (CR
/// 603.2, 702.3b, 609.4): the shared `effects::this_can_attack_as_though_it_didnt_have_defender` on the landfall trigger;
/// Krotiq Nestguard's activated ability uses the same helper.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        effects::this_can_attack_as_though_it_didnt_have_defender,
        "Landfall \u{2014} Whenever a land you control enters, this creature can attack this turn as though it didn't have defender.",
    )],
    ..oracle::SKYCLAVE_SQUID
};
