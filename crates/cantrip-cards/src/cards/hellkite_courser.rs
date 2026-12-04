use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection, up_to};
use cantrip_mechanics::{choose, delayed, effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "A commander you own" (CR 903.3): one of the commanders shown that the player choosing owns.
fn you_own(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.obj(card).owner == choice.chooser)
}

/// "You may put a commander you own from the command zone": up to one of them.
const A_COMMANDER_YOU_OWN: Selection = Selection::of(up_to(1), &[select::part(&(you_own as SelectFn), 0, "you own")]).called("commander");

/// "When this creature enters, you may put a commander you own from the command zone onto the battlefield. It gains haste.
/// Return it to the command zone at the beginning of the next end step." (CR 903.3, 903.3d, 611.2a, 603.7): the commanders in
/// the command zone are shown, any player's, and only one this ability's controller owns may be chosen. Putting it onto the
/// battlefield is no cast, so the commander tax does not grow (CR 903.8, the ruling). "It" is the permanent it became: one a
/// replacement sent elsewhere never became one, so it gains nothing and nothing returns it (CR 400.7). The haste lasts as long as
/// that permanent does, and the delayed return names it (CR 603.7c).
fn put_a_commander_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let commanders: Vec<ObjectId> = g.state().zone(Zone::COMMAND).iter().copied().filter(|&id| g.obj(id).commander).collect();
    let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, commanders, A_COMMANDER_YOU_OWN)?.first() else {
        return Ok(());
    };
    let commander = g.put_onto_battlefield(card, you, false)?;
    if !g.is_on_battlefield(commander) {
        return Ok(());
    }
    effects::gain_haste(g, item.object, commander);
    delayed::at_next_end_step(g, item, 0, Target::Object(commander));
    Ok(())
}

/// "Return it to the command zone": the commander, if it is still the permanent it was (CR 603.7c, 400.7: one that left the
/// battlefield is a new object and stays where it is, the ruling), whoever controls it now.
fn return_it_to_the_command_zone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.move_to(it, Zone::COMMAND);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_a_commander_onto_the_battlefield,
        "When this creature enters, you may put a commander you own from the command zone onto the battlefield. It gains haste. Return it to the command zone at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(return_it_to_the_command_zone, "Return it to the command zone.")],
    ..oracle::HELLKITE_COURSER
};
