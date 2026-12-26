use cantrip_api::*;
use cantrip_mechanics::attach::{attached_to_it, tap_enchanted};
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Enchant creature. When this Aura enters, if it was kicked, tap enchanted creature. Enchanted creature doesn't untap during its
/// controller's untap step." The tap is the enters trigger, put on the stack only when the Aura was kicked (CR 603.4, 702.33d), and
/// the Aura's "doesn't untap" is an ability of the Aura that holds the enchanted creature for as long as it stays attached (CR 502.3,
/// 303.4), kicked or not, so it is `untap_bans`, not a keyword of the creature.
pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{U}")),
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, tap_enchanted, "When this Aura enters, if it was kicked, tap enchanted creature.").condition(was_kicked)],
    untap_bans: &[attached_to_it],
    ..oracle::BUBBLE_SNARE
};
