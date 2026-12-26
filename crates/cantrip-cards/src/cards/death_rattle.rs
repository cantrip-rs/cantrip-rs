use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nongreen creature" (CR 115.1). "Green" is a word of the spell's text (CR 612.2).
fn nongreen_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Creature) && !c.colors.has(q.words(asker.source).color(Color::Green))
    })
}

/// "Destroy target nongreen creature. It can't be regenerated." (CR 701.8a, 701.19c): the shared destroy-first-target.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nongreen_creature)], effects::destroy_first_target_no_regen),
    ..oracle::DEATH_RATTLE
};
