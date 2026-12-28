use cantrip_api::*;
use cantrip_mechanics::{effects, history, mana, targets};
use cantrip_oracle as oracle;

/// "Target colorless creature that entered this turn" (CR 105.2c, 115.1, 400.7): colorless and a creature as it is now, whatever
/// it was as it entered; the entering is asked of the event history.
fn colorless_creature_that_entered_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).colors.is_empty() && history::entered_this_turn(q.history(), id))
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, effects::plus_one_counter_on_target, "{T}: Put a +1/+1 counter on target colorless creature that entered this turn.")
            .targets(&[target(colorless_creature_that_entered_this_turn)]),
    ],
    ..oracle::RUINS_OF_ORAN_RIEF
};
