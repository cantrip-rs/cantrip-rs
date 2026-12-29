use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target spell cast from a graveyard" (CR 115.1, 601.2a): the spell's zone of casting, as its cast was recorded, is a graveyard.
fn spell_cast_from_a_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if history::cast_from_graveyard(q.history(), id).is_some())
}

/// "Counter target spell cast from a graveyard. Draw a card." (CR 701.6, 121.1, 608.2c): the card is drawn whether or not the spell can be countered.
fn counter_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(spell_cast_from_a_graveyard)], counter_and_draw), ..oracle::LAQUATUSS_DISDAIN };
