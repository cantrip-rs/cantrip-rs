use cantrip_api::*;
use cantrip_mechanics::{history, replacements};
use cantrip_oracle as oracle;

/// "Each other nontoken creature you control enters with an additional +1/+1 counter on it" (CR 614.1c, 614.12).
fn another_nontoken_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && !q.obj(z.object).token
            && q.chars(z.object).is(CardType::Creature))
}

/// "Proliferate X times, where X is the number of nontoken creatures you control that entered this turn" (CR 701.34, 608.2h): X
/// is counted once, as the ability resolves, among the creatures you control then, whatever they were as they entered.
fn proliferate_for_each_that_entered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| !g.obj(id).token && g.chars(id).is(CardType::Creature) && history::entered_this_turn(g.history(), id))
        .count();
    for _ in 0..x {
        g.proliferate(you, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_nontoken_creature_enters_under_you,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )],
    abilities: &[ability(
        cost("{1}, {T}"),
        proliferate_for_each_that_entered,
        "{1}, {T}: Proliferate X times, where X is the number of nontoken creatures you control that entered this turn.",
    )],
    ..oracle::TROMELL_SEYMOURS_BUTLER
};
