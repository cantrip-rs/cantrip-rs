use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonartifact, nonblack creature" (CR 115.1).
fn nonartifact_nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Creature) && !c.is(CardType::Artifact)
            && !c.colors.has(q.words(asker.source).color(Color::Black))
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonartifact_nonblack_creature)], effects::destroy_first_target_no_regen),
    ..oracle::TERROR
};
