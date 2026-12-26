use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Target nonartifact, nonblack creature that attacked you this turn" (CR 115.1, 508.1): declared as an attacker of the caster, not of
/// a planeswalker they control, and no matter who controls it now. The color word is read through the spell's words (CR 612).
fn attacker_of_yours(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && t.object().is_some_and(|id| {
            let chars = q.chars(id);
            !chars.is(CardType::Artifact)
                && !chars.colors.has(q.words(asker.source).color(Color::Black))
                && q.history().this_turn().iter().any(
                    |r| matches!(r.event, Event::Attacks { attacker, defender: Target::Player(player), .. } if attacker == id && player == asker.controller),
                )
        })
}

/// "Gain control of target nonartifact, nonblack creature that attacked you this turn and put a -1/-0 counter on it." (CR 611.2a, 122.1).
fn influence(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
        g.add_counters(creature, CounterKind::Minus1Plus0, 1);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Cast this spell only after combat." (CR 506.8d).
    cast_only_if: Some(combat::cast_only_after_combat),
    spell: spell(&[target(attacker_of_yours)], influence),
    ..oracle::JABARIS_INFLUENCE
};
