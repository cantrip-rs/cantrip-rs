use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonland permanent you control" (CR 115.1): a nonland permanent whose controller is the caster. Only Rite of Undoing
/// prints it here; its opponent's half is `targets::NONLAND_PERMANENT_YOU_DONT_CONTROL`.
const NONLAND_PERMANENT_YOU_CONTROL: TargetSpec = target(targets::nonland_permanent_you_control_filter);

/// "Return target nonland permanent you control and target nonland permanent you don't control to their owners' hands" (CR
/// 115.3, 608.2b): each target still legal as it resolves returns to its owner's hand; one that is no longer legal does not
/// stop the other.
pub static CARD: CardDef = CardDef {
    spell: spell(&[NONLAND_PERMANENT_YOU_CONTROL, targets::NONLAND_PERMANENT_YOU_DONT_CONTROL], effects::return_each_target_to_hand),
    ..oracle::RITE_OF_UNDOING
};
