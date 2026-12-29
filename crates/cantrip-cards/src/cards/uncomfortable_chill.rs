use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -2/-0 until end of turn. Draw a card." (CR 611.2c, 121.1): two sentences, no target. The
/// -2/-0 reaches the opponents' creatures on the battlefield as the spell resolves, and the draw follows.
fn chill_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_your_opponents_control_get::<-2, 0>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], chill_then_draw), ..oracle::UNCOMFORTABLE_CHILL };
