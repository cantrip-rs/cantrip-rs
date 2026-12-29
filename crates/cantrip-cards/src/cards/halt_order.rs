use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Artifact spell" (CR 115.1a, 301.1): a spell on the stack with the card type artifact, a creature as well or not.
fn artifact_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact))
}

/// "Counter target artifact spell. Draw a card." (CR 701.6, 121.1, 608.2c): the card is drawn whether or not the spell can be countered.
fn counter_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_spell)], counter_and_draw),
    ..oracle::HALT_ORDER
};
