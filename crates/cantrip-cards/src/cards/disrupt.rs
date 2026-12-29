use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target instant or sorcery spell unless its controller pays {1}. Draw a card." (CR 118.12a, 701.6a, 121.1): the card is
/// drawn whether or not {1} was paid (the ruling); with its one target gone the spell doesn't resolve (CR 608.2b).
fn counter_unless_pays_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target_unless_pays::<1>(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], counter_unless_pays_then_draw),
    ..oracle::DISRUPT
};
