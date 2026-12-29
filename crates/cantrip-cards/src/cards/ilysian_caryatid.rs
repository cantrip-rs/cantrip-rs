use cantrip_api::*;
use cantrip_mechanics::ferocious;
use cantrip_oracle as oracle;

/// "Add one mana of any color. If you control a creature with power 4 or greater, add two mana of any one color instead."
/// (CR 605.1a, 605.3b, 614.1a): the power is asked as the ability resolves, and both mana are the one color.
fn add_one_or_two(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let amount = if ferocious::you_control_asked(g, asker) { 2 } else { 1 };
    g.add_mana(asker.controller, color.mana(), amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_any_color(1).by(add_one_or_two),
        "{T}: Add one mana of any color. If you control a creature with power 4 or greater, add two mana of any one color instead.",
    )],
    ..oracle::ILYSIAN_CARYATID
};
