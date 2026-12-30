use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Attacking creatures get -2/-0 until end of turn. Draw a card." (CR 611.2c): the creatures attacking as the spell resolves,
/// whoever controls them, then the draw as a sentence of its own (CR 608.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::attacking_creatures_get(g, item.object, -2, 0);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::HYDROLASH };
