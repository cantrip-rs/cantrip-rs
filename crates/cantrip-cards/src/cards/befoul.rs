use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target land or nonblack creature" (CR 115.1, 105.2): a permanent that is a land, or a creature that is not black, read
/// through the words of Befoul's text (CR 612.2).
fn land_or_nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Land) || (c.is(CardType::Creature) && !c.colors.has(q.words(asker.source).color(Color::Black)))
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(land_or_nonblack_creature)], effects::destroy_first_target_no_regen),
    ..oracle::BEFOUL
};
