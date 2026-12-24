use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +3/+3, must be blocked if able, and is goaded" (CR 509.1c, 701.15): the must-be-blocked requirement is
/// `attach::attached_attacker_must_be_blocked_if_able` (shared with The Masamune), and the goader is this Aura's controller
/// (CR 701.15b), read through `attach::attached_to_it`.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<3, 3>, "Enchanted creature gets +3/+3.")],
    must_be_blocked: &[attach::attached_attacker_must_be_blocked_if_able],
    goads: &[attach::attached_to_it],
    ..oracle::PREDATORY_IMPETUS
};
