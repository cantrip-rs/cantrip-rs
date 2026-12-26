use cantrip_api::*;
use cantrip_mechanics::{choose, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Planeswalkers you control have "[0]: Proliferate" and "[−12]: Take an extra turn after this one"" (CR 613.1f, 606.3): one effect, so one
/// static ability.
fn have_both_loyalty_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::has_delayed_ability::<0>(view, source, chars);
    statics::has_delayed_ability::<1>(view, source, chars);
}

/// "Choose a counter on target permanent. Put an additional counter of that kind on that permanent" (CR 608.2d, 122.1): a permanent with no
/// counter on it gets none.
fn another_counter_of_a_chosen_kind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let kinds: Vec<CounterKind> = g.obj(target).counter_kinds().map(|(kind, _)| kind).collect();
    if let Some(kind) = choose::counter_kind(g, item, &kinds)? {
        g.add_counters(target, kind, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[
        ability(loyalty(0), |g, item| g.proliferate(item.controller, item.object), "0: Proliferate."),
        ability(loyalty(-12), effects::take_an_extra_turn, "\u{2212}12: Take an extra turn after this one."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_planeswalkers,
        have_both_loyalty_abilities,
        "Planeswalkers you control have \"0: Proliferate\" and \"\u{2212}12: Take an extra turn after this one.\"",
    )],
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        another_counter_of_a_chosen_kind,
        "Whenever you cast a noncreature spell, choose a counter on target permanent. Put an additional counter of that kind on that permanent.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::ICHORMOON_GAUNTLET
};
