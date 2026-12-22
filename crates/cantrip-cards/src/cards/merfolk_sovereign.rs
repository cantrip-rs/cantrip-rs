use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Other Merfolk creatures you control get +1/+1." (CR 613.4c, 205.3m): a layer 7c continuous effect that excludes the source
/// (`other_creatures_of_subtype_you_control`) and covers only Merfolk you control.
const LORD: &str = "Other Merfolk creatures you control get +1/+1.";

/// "{T}: Target Merfolk creature can't be blocked this turn." (CR 602.2, 302.6, 115.1): the tap is the cost, so a creature that
/// is summoning sick cannot use it. The effect is `effects::target_creature_cant_be_blocked_this_turn`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_cant_be_blocked_this_turn, "{T}: Target Merfolk creature can't be blocked this turn.")
        .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Merfolk) }>)])],
    statics: &[static_ability(Layer::PtModify, other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>, plus_pt::<1, 1>, LORD)],
    ..oracle::MERFOLK_SOVEREIGN
};
