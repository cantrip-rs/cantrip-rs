use cantrip_api::*;
use cantrip_mechanics::{choose, effects, pump, select, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Choose any number of creatures with different powers" (CR 608.2d): a creature is addable when its power (CR 208.1) is not the
/// power of a creature already chosen, and the choice is complete when no two chosen creatures have the same power.
fn different_powers(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen: Vec<Option<i32>> = choice.selected.iter().map(|&id| q.chars(id).power).collect();
    let mut distinct = chosen.clone();
    distinct.sort();
    distinct.dedup();
    let complete = distinct.len() == chosen.len();
    let addable = cantrip_api::select::Bits::of(choice.candidates.len(), |i| !chosen.contains(&q.chars(choice.candidates[i]).power));
    Verdict { complete, addable }
}

/// "At the beginning of combat on your turn, choose any number of creatures with different powers. Each of them gets +X/+X and gains
/// vigilance until end of turn, where X is this creature's power" (CR 608.2h): the choice is made as the ability resolves, among all
/// creatures, whoever controls them. X is this creature's power then, or its last known power once it has left the battlefield; a
/// negative X counts as 0 (CR 107.1b).
fn pump_chosen_by_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let eligible = effects::creatures_on_the_battlefield(g);
    let rule = select::Selection::new(select::ANY_NUMBER).with(select::part(&(different_powers as SelectFn), 0, "with different powers"));
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, eligible, rule)?;
    let x = targets::power_or_last_known(g, item.object).max(0);
    instruction(g, |g| {
        for creature in chosen {
            pump(g, item.object, creature, x, x);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        pump_chosen_by_this_power,
        "At the beginning of combat on your turn, choose any number of creatures with different powers. Each of them gets +X/+X and gains vigilance until end of turn, where X is this creature's power.",
    )],
    ..oracle::SIGARDIAN_ZEALOT
};
