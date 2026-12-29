use cantrip_api::*;
use cantrip_mechanics::creatures_you_control;
use cantrip_oracle as oracle;

/// "{T}: Add {G}. If you control four or more creatures, add {G}{G} instead." (CR 605.1a, 605.3b): the creatures its controller
/// controls are counted as the ability resolves, read through the layers (CR 613), the Druid among them; four or more gives
/// {G}{G} in place of {G}, never more.
fn add_one_green_or_two_if_four_creatures(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let amount = if creatures_you_control(g, asker.controller) >= 4 { 2 } else { 1 };
    g.add_mana(asker.controller, Mana::G, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_one_green_or_two_if_four_creatures),
        "{T}: Add {G}. If you control four or more creatures, add {G}{G} instead.",
    )],
    ..oracle::LEAFKIN_DRUID
};
