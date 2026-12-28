use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target blue instant spell." (CR 115.1, 105.2, 205.2a): a spell on the stack that is blue and has the card type instant.
fn blue_instant_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Instant) && q.chars(id).colors.has(q.words(asker.source).color(Color::Blue)))
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(blue_instant_spell)], effects::counter_first_target), ..oracle::GUTTURAL_RESPONSE };
