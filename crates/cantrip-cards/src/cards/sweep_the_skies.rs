use cantrip_api::*;
use cantrip_mechanics::{sunburst, tokens};
use cantrip_oracle as oracle;

/// "Converge \u{2014} Create a 1/1 colorless Thopter artifact creature token with flying for each color of mana spent to cast this
/// spell" (CR 111.1, 601.2h): one token for each color spent (`sunburst::colors_spent`). Colorless is not a color (CR 105.1): of the mana
/// paid for {X} the colored counts and the colorless does not (CR 107.3).
fn thopter_for_each_color_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = sunburst::colors_spent(g, item.object) as u32;
    tokens::create(g, item.controller, &tokens::THOPTER, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], thopter_for_each_color_spent), ..oracle::SWEEP_THE_SKIES };

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
