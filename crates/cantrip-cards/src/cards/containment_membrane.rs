use cantrip_api::*;
use cantrip_mechanics::{attach::attached_to_it, surge, targets};
use cantrip_oracle as oracle;

/// "Surge {U}" (CR 702.117a): cast for {U} if you have cast another spell this turn.
/// "Enchant creature. Enchanted creature doesn't untap during its controller's untap step." (CR 303.4, 502.3): the ban is
/// the Aura's, only while it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    ways: &[surge::way(mana("{U}"), "Surge {U}")],
    untap_bans: &[attached_to_it],
    ..oracle::CONTAINMENT_MEMBRANE
};
