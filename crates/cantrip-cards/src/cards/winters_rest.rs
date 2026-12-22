use cantrip_api::*;
use cantrip_mechanics::attach::{attached_to_it, tap_enchanted};
use cantrip_mechanics::{snow, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "As long as you control another snow permanent, enchanted creature doesn't untap during its controller's untap step" (CR 502.3,
/// 611.3a): asked as the untap step begins; "you" is the Aura's controller.
fn enchanted_creature_held(q: &dyn Query, asker: &Asker, affected: ObjectId) -> bool {
    attached_to_it(q, asker, affected) && snow::another_snow_permanent_you_control(q, asker)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, tap_enchanted, "When this Aura enters, tap enchanted creature.")],
    untap_bans: &[enchanted_creature_held],
    ..oracle::WINTERS_REST
};
