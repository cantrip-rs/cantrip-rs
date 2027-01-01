use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add X mana of any one color, where X is the amount of life you gained this turn." (CR 106.4, 605.1a): all the life
/// gained this turn, whatever was lost (the 2021-04-16 ruling), as the ability resolves; with none, no mana is added.
fn add_life_gained_mana_of_one_color(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let gained = g.history().life_gained(asker.controller);
    if let Some(color) = color
        && gained > 0
    {
        g.add_mana(asker.controller, color.mana(), gained);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        mana_ability(
            TAP,
            add_by(add_life_gained_mana_of_one_color).choose_color(),
            "{T}: Add X mana of any one color, where X is the amount of life you gained this turn.",
        ),
    ],
    ..oracle::ACCOMPLISHED_ALCHEMIST
};
