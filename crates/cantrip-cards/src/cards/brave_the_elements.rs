use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Choose a color. White creatures you control gain protection from the chosen color until end of turn." (CR 611.2a, 702.16a):
/// the color is chosen as the spell resolves (CR 608.2d), and only the creatures that are white when it resolves gain it.
fn white_creatures_gain_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let white = g.words(item.object).color(Color::White);
    effects::creatures_you_control_gain_protection_from_chosen_color(g, item, Some(white))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], white_creatures_gain_protection),
    ..oracle::BRAVE_THE_ELEMENTS
};
