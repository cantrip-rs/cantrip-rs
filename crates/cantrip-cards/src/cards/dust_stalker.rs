use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "if you control no other colorless creatures" (CR 603.4): the negation of `statics::you_control_another_colorless_creature`,
/// asked of this creature's controller. This creature is colorless itself, so it is not counted.
fn you_control_no_other_colorless_creature(q: &dyn Query, asker: &Asker) -> bool {
    !statics::you_control_another_colorless_creature(q, asker)
}

/// "At the beginning of each end step, if you control no other colorless creatures, return this creature to its owner's hand."
/// (CR 603.2, 603.4, 400.3): the condition is checked when the step begins and again as the trigger resolves, and the creature
/// goes back to hand only if it is still on the battlefield. Haste is a core keyword in the content data.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::return_this_to_hand,
        "At the beginning of each end step, if you control no other colorless creatures, return this creature to its owner's hand.",
    )
    .condition(you_control_no_other_colorless_creature)],
    ..oracle::DUST_STALKER
};
