use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "A second target permanent" (CR 115.1): any player's permanent, but not the one the first target chose - the two targets
/// must be different permanents (Daghatar the Adamant's ruling for the same wording, 2014-11-24).
fn second_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)) && !q.chosen_targets().contains(&t)
}

/// "Move a counter from target permanent you control onto a second target permanent" (CR 122.5, 608.2d): the kind is
/// chosen as the ability resolves, among the kinds on the first permanent (the rulings), and one counter of it is removed
/// from the first and put onto the second. If either target is illegal by now, no counter is removed or put (the rulings,
/// CR 608.2b); a first permanent with no counters has nothing to move.
fn move_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(onto)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind(item.controller, item.object, from)? else { return Ok(()) };
    g.move_counters(from, onto, kind, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}, {T}"),
            move_a_counter,
            "{1}, {T}: Move a counter from target permanent you control onto a second target permanent. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::PERMANENT_YOU_CONTROL, target(second_permanent)]),
    ],
    ..oracle::NESTING_GROUNDS
};
