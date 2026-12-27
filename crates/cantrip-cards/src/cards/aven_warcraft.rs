use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects, threshold};
use cantrip_oracle as oracle;

/// "Creatures you control get +0/+2 until end of turn. Threshold — If there are seven or more cards in your graveyard, choose a color.
/// Creatures you control also gain protection from the chosen color until end of turn" (CR 608.2c, 611.2c, 702.16a): the color is
/// chosen after the first sentence has been followed.
fn warcraft(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_get::<0, 2>(g, item)?;
    g.end_sentence();
    if threshold(g, item.controller) {
        let color = choose_color(g, item.controller, item.object)?;
        effects::creatures_you_control_where_gain_protection(g, item, ColorSet::of(color), |_, _| true);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], warcraft), ..oracle::AVEN_WARCRAFT };
