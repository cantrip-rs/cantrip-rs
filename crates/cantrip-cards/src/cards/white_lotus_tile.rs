use cantrip_api::*;
use cantrip_mechanics::greatest_number_sharing_a_creature_type;
use cantrip_mechanics::mana::enters_tapped;
use cantrip_oracle as oracle;

/// "{T}: Add X mana of any one color, where X is the greatest number of creatures you control that have a creature type in common"
/// (CR 605.1a, 106.3, 106.5): the color chosen as it is activated, X as it resolves (a mana ability resolves at once).
fn add_x_of_the_chosen_color(g: &mut dyn Game, asker: &Asker, chosen: Option<Color>) -> Result<(), Suspend> {
    let Some(chosen) = chosen else { return Ok(()) };
    let x = greatest_number_sharing_a_creature_type(g, asker.controller);
    g.add_mana(asker.controller, chosen.mana(), x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped),
    abilities: &[mana_ability(
        TAP,
        add_by(add_x_of_the_chosen_color).choose_color(),
        "{T}: Add X mana of any one color, where X is the greatest number of creatures you control that have a creature type in common.",
    )],
    ..oracle::WHITE_LOTUS_TILE
};
