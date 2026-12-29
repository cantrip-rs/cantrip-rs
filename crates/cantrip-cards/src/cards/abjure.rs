use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// A blue permanent, the color word the text has now (CR 612). The sacrificed permanent is one you control (CR 118.3).
fn blue_permanent(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// "As an additional cost to cast this spell, sacrifice a blue permanent. Counter target spell." (CR 118.8, 701.6).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    additional_cost: Some(Cost::sacrifice(1, blue_permanent)),
    ..oracle::ABJURE
};
