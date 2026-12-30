use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -4/-0 until end of turn. Draw a card." (CR 611.2c, 121.1): the creatures are the ones
/// on the battlefield as this resolves; then the controller draws one card.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_your_opponents_control(g, item, -4, 0);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BLINDING_SPRAY };
