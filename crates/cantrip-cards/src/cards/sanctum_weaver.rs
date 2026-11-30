use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add X mana of any one color, where X is the number of enchantments you control" (CR 605.1a, 106.4, 106.5): the color is
/// chosen as the ability is activated, the enchantments (Sanctum Weaver itself among them) counted through the layers as it
/// resolves; a count of none adds no mana (as in White Lotus Tile).
fn add_x_of_the_chosen_color(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let x = g.permanents_of(asker.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Enchantment)).count();
    g.add_mana(asker.controller, color.mana(), x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_x_of_the_chosen_color).choose_color(),
        "{T}: Add X mana of any one color, where X is the number of enchantments you control.",
    )],
    ..oracle::SANCTUM_WEAVER
};
