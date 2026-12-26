use cantrip_api::*;
use cantrip_mechanics::{cloak, library, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Target nontoken creature you own" (CR 115.1, 108.3): whoever controls it.
fn nontoken_creature_you_own(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::is_a_creature(q, t) && !q.obj(id).token && q.obj(id).owner == asker.controller)
}

/// "Exile target nontoken creature you own and the top two cards of your library in a face-down pile, shuffle that pile, then cloak those
/// cards. They enter tapped." (CR 406.3, 701.24a, 701.58a): cloaked together in the order the shuffle gave, so nobody else learns which
/// is which.
fn exile_shuffle_and_cloak(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut pile = vec![creature];
    pile.extend(top_of_library(g, item.controller, 2));
    let shuffled = library::exile_in_a_shuffled_pile(g, &pile);
    cloak::cloak(g, item.controller, &shuffled, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nontoken_creature_you_own)], exile_shuffle_and_cloak),
    ..oracle::BECOME_ANONYMOUS
};
