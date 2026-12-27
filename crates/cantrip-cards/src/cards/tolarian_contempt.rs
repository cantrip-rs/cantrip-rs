use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a rejection counter on each creature your opponents control" (CR 122.1, 608.2c): every creature an opponent of this
/// enchantment's controller controls as it resolves gets one rejection counter, all of them at once (CR 608.2, 101.4).
fn rejection_counter_on_each_creature_your_opponents_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::Rejection, 1);
    Ok(())
}

/// "For each opponent, ... up to one target creature they control with a rejection counter on it" (CR 115.1d, 601.2c): a slot for
/// each opponent, in seat order, of a creature that opponent controls with a rejection counter on it, none chosen allowed.
fn rejected_creature_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if targets::controlled_by_slot_opponent(q, id)
            && q.chars(id).is(CardType::Creature)
            && q.obj(id).counters(CounterKind::Rejection) > 0)
}

const FOR_EACH_OPPONENT: TargetSpec = target(rejected_creature_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Creature {player} controls with a rejection counter on it to put into its owner's library");

/// "That creature's owner puts it on their choice of the top or bottom of their library" (CR 608.2b): the creatures still legal as
/// the ability resolves, all at once (`library::owners_put_each_on_top_or_bottom`). One player may own several, under other players'
/// control (the ruling).
fn owner_puts_each_target_on_top_or_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    library::owners_put_each_on_top_or_bottom(g, item.object, &creatures)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            rejection_counter_on_each_creature_your_opponents_control,
            "When this enchantment enters, put a rejection counter on each creature your opponents control.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            owner_puts_each_target_on_top_or_bottom,
            "At the beginning of your end step, for each opponent, choose up to one target creature they control with a rejection counter on it. That creature's owner puts it on their choice of the top or bottom of their library.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
    ],
    ..oracle::TOLARIAN_CONTEMPT
};
