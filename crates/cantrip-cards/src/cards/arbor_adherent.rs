use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add X mana of any one color, where X is the greatest toughness among other creatures you control." (CR 605.1a, 208.1):
/// read through the layers as it resolves, never this creature itself; with no other creature (or none with a positive
/// toughness, CR 107.1b) it adds none. The color is chosen as it is activated (CR 106.5).
fn add_x_of_other_toughness(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let x = g
        .permanents_of(asker.controller)
        .into_iter()
        .filter(|&id| id != asker.source)
        .map(|id| g.chars(id))
        .filter(|c| c.is(CardType::Creature))
        .filter_map(|c| c.toughness)
        .max()
        .unwrap_or(0)
        .max(0);
    g.add_mana(asker.controller, color.mana(), x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        mana_ability(
            TAP,
            add_by(add_x_of_other_toughness).choose_color(),
            "{T}: Add X mana of any one color, where X is the greatest toughness among other creatures you control.",
        ),
    ],
    ..oracle::ARBOR_ADHERENT
};
