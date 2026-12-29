use cantrip_api::*;
use cantrip_mechanics::devotion::devotion;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Add an amount of mana of that color equal to your devotion to that color" (CR 700.5): the color is named as the ability is
/// activated and the devotion counted as it resolves (a mana ability, CR 605.3b).
fn add_devotion(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let amount = devotion(g, asker.controller, color);
    if amount > 0 {
        g.add_mana(asker.controller, color.mana(), amount);
    }
    Ok(())
}

/// "Nyx Lotus enters tapped" (CR 614.1c) and "{T}: Choose a color. Add an amount of mana of that color equal to your devotion to
/// that color." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_any_color(1).by(add_devotion), "{T}: Choose a color. Add an amount of mana of that color equal to your devotion to that color.")],
    ..oracle::NYX_LOTUS
};
