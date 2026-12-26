use cantrip_api::*;
use cantrip_mechanics::{megamorph, triggers};
use cantrip_oracle as oracle;

/// "Counter all abilities your opponents control" (CR 701.6a, 113.3b-c): every activated and triggered ability of theirs on the stack as
/// this resolves. A mana ability is never there, and a spell is no ability.
fn counter_their_abilities(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let state = g.state();
    let theirs: Vec<(ObjectId, usize)> = state
        .stack
        .iter()
        .enumerate()
        .filter(|(_, on_stack)| on_stack.kind != StackKind::Spell && state.opponents(item.controller).any(|opponent| opponent == on_stack.controller))
        .map(|(at, on_stack)| (on_stack.object, at))
        .collect();
    g.counter_items(&theirs);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{1}{U}")), "Megamorph {1}{U}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, counter_their_abilities, "When this creature is turned face up, counter all abilities your opponents control.")],
    ..oracle::KADENAS_SILENCER
};
