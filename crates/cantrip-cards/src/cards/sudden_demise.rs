use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects};
use cantrip_oracle as oracle;

/// "Choose a color. Sudden Demise deals X damage to each creature of the chosen color." The color is chosen as the spell resolves
/// (CR 105.1, 608.2d), and the damage is one event dealt to every creature of that color on the battlefield (CR 120.3, 608.2c). The
/// chosen color is no word of the spell, so a text change doesn't touch it (CR 612.2).
fn sudden_demise_deals_x_to_each_creature_of_the_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    effects::damage_each_creature_where(g, item, item.x, |g, id| g.chars(id).colors.has(color));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], sudden_demise_deals_x_to_each_creature_of_the_chosen_color),
    ..oracle::SUDDEN_DEMISE
};
