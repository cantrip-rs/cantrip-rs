use cantrip_api::*;
use cantrip_mechanics::{lands, you_control_a_planeswalker_of_type};
use cantrip_oracle as oracle;

/// "{T}: Add {G} or {U}. If you control a Nissa planeswalker, you gain 2 life." (CR 605.1a, 605.3b): the controller chooses the
/// colour, the mana is added, then the life is gained if the condition holds; a mana ability that does not use the stack.
fn add_chosen_color_and_gain_two_if_nissa(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    if let Some(c) = color {
        g.add_mana(asker.controller, c.mana(), 1);
    }
    if you_control_a_planeswalker_of_type::<{ lands::sub(Subtype::Nissa) }>(g, asker) {
        g.gain_life(asker.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_one_of(&[Color::Green, Color::Blue]).by(add_chosen_color_and_gain_two_if_nissa),
        "{T}: Add {G} or {U}. If you control a Nissa planeswalker, you gain 2 life.",
    )],
    ..oracle::AVID_RECLAIMER
};
