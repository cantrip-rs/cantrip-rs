use cantrip_api::*;
use cantrip_mechanics::{attractions, choose, delayed, effects};
use cantrip_oracle as oracle;

const EXILE: Question =
    Question::new("Exile", "exile the chosen creatures?", "They return at the beginning of the next end step", "Exile them", "Let them fight").no_default();

/// "[A player] chooses a creature they control": not targeted, and none if they control none.
fn chooses_a_creature_they_control(g: &mut dyn Game, player: PlayerId, item: &StackItem) -> Result<Option<ObjectId>, Suspend> {
    let theirs: Vec<Target> =
        effects::creatures_on_the_battlefield(&*g).into_iter().filter(|&id| g.controller(id) == player).map(Target::Object).collect();
    Ok(choose::one_target(g, player, item.object, theirs, "Choose a creature you control")?.and_then(Target::object))
}

/// "Visit — Choose an opponent. They choose a creature they control, then you choose a creature you control. You may exile the
/// chosen creatures. If you do, return them to the battlefield under their owners' control at the beginning of the next end step.
/// Otherwise, the chosen creatures fight each other." Nothing is targeted (CR 608.2d). When one of the two players controls no
/// creature the other still chooses, and the one chosen creature may be exiled; left there it has none to fight (CR 701.14b).
fn date_or_duel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let Some(opponent) = choose::player(g, you, item.object, opponents, "ChoosesACreature", 0)? else { return Ok(()) };
    let theirs = chooses_a_creature_they_control(g, opponent, item)?;
    let yours = chooses_a_creature_they_control(g, you, item)?;
    let chosen: Vec<ObjectId> = theirs.into_iter().chain(yours).collect();
    if chosen.is_empty() {
        return Ok(());
    }
    if effects::ask_may(g, you, item.object, Purpose::Ask(&EXILE))? {
        let exiled = g.exile_all(&chosen);
        delayed::at_next_end_step_about(g, item, 0, &exiled);
    } else if let (Some(theirs), Some(yours)) = (theirs, yours) {
        g.fight(theirs, yours);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        date_or_duel,
        "Visit — Choose an opponent. They choose a creature they control, then you choose a creature you control. You may exile the chosen creatures. If you do, return them to the battlefield under their owners' control at the beginning of the next end step. Otherwise, the chosen creatures fight each other.",
    )],
    delayed: &[delayed_trigger(
        delayed::return_exiled_to_battlefield,
        "return them to the battlefield under their owners' control at the beginning of the next end step.",
    )],
    ..oracle::TUNNEL_OF_LOVE
};
