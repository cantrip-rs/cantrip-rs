use cantrip_api::*;
use cantrip_mechanics::{clash, delayed, effects, targets};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("AddSpellsManaValue", "add {C} equal to the mana value of the spell?", "All of it or none", "Add it", "Don't");

/// "Counter target spell. Clash with an opponent. If you win, at the beginning of your next main phase, ..." (CR 701.6, 701.30,
/// 603.7): the clash comes even if the spell can't be countered.
fn counter_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = cantrip_mechanics::counter_target(g, item, 0) else { return Ok(()) };
    if clash::with_an_opponent(g, item)?.won {
        delayed::at_your_next_main_phase(g, item, 0, Target::Object(spell));
    }
    Ok(())
}

/// "You may add an amount of {C} equal to that spell's mana value": the value it had on the stack (CR 608.2h), all of it or none
/// (the ruling). Nothing is asked about a spell with mana value 0.
fn may_add_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let value = g.mana_value(spell);
    if value > 0 && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_mana(item.controller, Mana::C, value);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_and_clash),
    delayed: &[delayed_trigger(may_add_mana, "You may add an amount of {C} equal to that spell's mana value.")],
    ..oracle::SCATTERING_STROKE
};
