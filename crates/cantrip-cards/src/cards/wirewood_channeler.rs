use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add X mana of any one color, where X is the number of Elves on the battlefield." (CR 605.1a, 106.4, 106.5): every
/// player's Elves, this one among them, counted through the layers as it resolves, "Elf" read through this card's text (CR
/// 612.2); a noncreature Elf (a Kindred permanent) counts. The color is chosen as it is activated; with no Elf it adds none.
fn add_x_for_each_elf(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let elf = g.words(asker.source).subtype(Subtype::Elf);
    let x = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(elf)).count();
    g.add_mana(asker.controller, color.mana(), x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_x_for_each_elf).choose_color(),
        "{T}: Add X mana of any one color, where X is the number of Elves on the battlefield.",
    )],
    ..oracle::WIREWOOD_CHANNELER
};
