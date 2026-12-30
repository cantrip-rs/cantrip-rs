use cantrip_api::*;
use cantrip_oracle as oracle;

/// The creature cards are counted as the ability resolves; the color was chosen as it was activated (CR 605.1a).
fn add_creature_cards_in_your_graveyard_mana(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let n = cantrip_mechanics::creature_cards_in_graveyard(g, asker.controller);
    g.add_mana(asker.controller, color.mana(), n as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_creature_cards_in_your_graveyard_mana).choose_color(),
        "{T}: Add X mana of any one color, where X is the number of creature cards in your graveyard.",
    )],
    ..oracle::DEATHBLOOM_RITUALIST
};
