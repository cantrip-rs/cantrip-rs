use cantrip_api::*;
use cantrip_mechanics::vivid;
use cantrip_oracle as oracle;

/// "You draw X cards and gain X life, where X is the number of colors among permanents you control and spells you've cast this turn"
/// (CR 105.2, 608.2h). The colors are the union of the colors of the permanents you control, each as the layers make it now, and of
/// the spells you have cast this turn, each as it was cast (`Cast::chars`, which holds the last-known colors). Each color counts once
/// however many have it, and colorless is no color. The spell itself, cast this turn, is one of those spells.
fn draw_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut colors = vivid::colors(g, you);
    for cast in g.history().casts_by(you) {
        colors = ColorSet(colors.0 | cast.chars(g).colors.0);
    }
    let x = colors.iter().count() as u32;
    g.draw(you, x);
    g.gain_life(you, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_and_gain_life), ..oracle::FIRST_FAMILY };
