use cantrip_api::*;
use cantrip_mechanics::{lands, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "{T}: Add X mana of any one color, where X is the number of Allies you control." (CR 605.1a, 106.4): the Allies you control
/// are counted as the ability resolves, this Druid among them (it is an Ally); the color is chosen as it is activated.
fn add_x_for_each_ally(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let ally = lands::word(g, asker.source, lands::sub(Subtype::Ally));
    let x = permanents_with_subtype_you_control(g, asker.controller, ally);
    g.add_mana(asker.controller, color.mana(), x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_x_for_each_ally).choose_color(),
        "{T}: Add X mana of any one color, where X is the number of Allies you control.",
    )],
    ..oracle::HARABAZ_DRUID
};
