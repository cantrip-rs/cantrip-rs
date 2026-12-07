use cantrip_api::*;
use cantrip_mechanics::{choose_color_for, lands};
use cantrip_oracle as oracle;

/// "As this land enters, you may reveal a Dragon card from your hand. This land enters tapped unless you revealed a Dragon card
/// this way or you control a Dragon." then "As this land enters, choose a color." (CR 614.12, 614.1c-d, 607.2d), in that order.
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    lands::enters_tapped_unless_you_reveal_or_control::<{ lands::sub(Subtype::Dragon) }>(g, entering)?;
    entering.chosen_color = Some(choose_color_for(g, entering.controller, entering.object, ColorUse::Benefit)?);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "{T}: Add one mana of the chosen color." (CR 605.1a, 106.5): the shared mana ability.
    enters: Some(enters),
    abilities: &[lands::TAP_FOR_THE_CHOSEN_COLOR],
    ..oracle::TEMPLE_OF_THE_DRAGON_QUEEN
};
