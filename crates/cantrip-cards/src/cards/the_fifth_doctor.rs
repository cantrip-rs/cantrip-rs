use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control that didn't attack or enter this turn. Untap those creatures." The
/// creatures are the ones its controller has as the ability resolves, filtered once by the attack and entry history (CR 608.2c,
/// 608.2h, 400.7): the counters go on all at once (CR 122.1, 701.26b), and exactly those creatures untap, together.
fn counter_and_untap_each_creature_that_did_not_attack_or_enter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.history().attacked_this_turn(id) && !history::entered_this_turn(g.history(), id))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    g.end_sentence();
    g.untap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        counter_and_untap_each_creature_that_did_not_attack_or_enter,
        "Peaceful Coexistence \u{2014} At the beginning of your end step, put a +1/+1 counter on each creature you control that didn't attack or enter this turn. Untap those creatures.",
    )],
    ..oracle::THE_FIFTH_DOCTOR
};
