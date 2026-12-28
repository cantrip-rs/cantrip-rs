use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target noncreature spell. Draw a card." (CR 701.6, 121.1, 608.2c): the card is drawn whether or not the spell can be countered.
fn counter_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], counter_and_draw),
    ..oracle::SCATTER_ARC
};
