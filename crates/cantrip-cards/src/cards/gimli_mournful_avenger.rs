use cantrip_api::*;
use cantrip_mechanics::{fight, history, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Gimli has indestructible as long as two or more creatures died under your control this turn." (CR 604.1, 613.1f, 700.4): only
/// Gimli, counted from the history, so creatures that died before he arrived count (the ruling).
fn itself_while_two_creatures_died(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = view.state();
    affected == source && history::creatures_died_in(view.history(), state, Some(state.obj(source).controller), |_| true) >= 2
}

/// "Put a +1/+1 counter on Gimli. When this ability resolves for the third time this turn, Gimli fights up to one target creature
/// you don't control." (CR 122.1, 603.12, 608.2n): the resolutions of this ability this turn are counted from the history
/// (`History::resolutions`), this one's own record being made after it has run; only the third one has the reflexive trigger,
/// whether or not the counter could be put on (the source gone).
fn counter_and_on_the_third_resolution_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    g.end_sentence();
    if g.history().resolutions(item) == 2 {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES,
        counter_and_on_the_third_resolution_fight,
        "Whenever another creature you control dies, put a +1/+1 counter on Gimli. When this ability resolves for the third time this turn, Gimli fights up to one target creature you don't control.",
    )],
    delayed: &[delayed_trigger(fight::this_fights_first_target, "Gimli fights up to one target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_two_creatures_died,
        statics::have_indestructible,
        "Gimli has indestructible as long as two or more creatures died under your control this turn.",
    )],
    ..oracle::GIMLI_MOURNFUL_AVENGER
};
