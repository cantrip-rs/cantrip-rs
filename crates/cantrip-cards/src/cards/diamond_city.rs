use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Move a shield counter from this land onto target creature." (CR 122.5, 608.2b): nothing moves if this has none, or the
/// creature can't have one put on it.
fn move_a_shield_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.move_counters(item.object, creature, CounterKind::Shield, 1);
    Ok(())
}

/// "Activate only if two or more creatures entered the battlefield under your control this turn." (CR 602.5, 603.6a)
fn two_creatures_entered_under_your_control(q: &dyn Query, asker: &Asker) -> bool {
    history::creatures_entered_under_control_this_turn(q.history(), asker.controller) >= 2
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Shield as usize }>),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            TAP,
            move_a_shield_counter,
            "{T}: Move a shield counter from this land onto target creature. Activate only if two or more creatures entered the battlefield under your control this turn.",
        )
        .targets(&[targets::CREATURE])
        .condition(two_creatures_entered_under_your_control),
    ],
    ..oracle::DIAMOND_CITY
};
