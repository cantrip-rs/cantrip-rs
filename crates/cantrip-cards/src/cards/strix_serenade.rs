use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Target artifact, creature, or planeswalker spell" (CR 115.1): a spell on the stack with any of those card types.
fn artifact_creature_or_planeswalker_spell(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id) && {
            let c = q.chars(id);
            c.is(CardType::Artifact) || c.is(CardType::Creature) || c.is(CardType::Planeswalker)
        })
}

/// "Counter target artifact, creature, or planeswalker spell. Its controller creates a 2/2 blue Bird creature token with
/// flying." (CR 701.6a, 111.2): its controller is the one it had on the stack (CR 608.2h), and the Bird comes even when the
/// spell can't be countered (the card's ruling); if the target is no longer legal, nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    tokens::create(g, controller, &tokens::BLUE_BIRD, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_BIRD];

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_creature_or_planeswalker_spell)], effect),
    ..oracle::STRIX_SERENADE
};
