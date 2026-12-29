use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects};
use cantrip_oracle as oracle;

/// "Choose a color. Sudden Demise deals X damage to each creature of the chosen color." The color is chosen as the spell resolves
/// (CR 105.1, 608.2d), and the damage is one event dealt to every creature of that color on the battlefield (CR 120.3, 608.2c).
fn sudden_demise_deals_x_to_each_creature_of_the_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    let creatures = effects::creatures_on_the_battlefield_of_color(g, item.object, color);
    let hits: Vec<(ObjectId, Target, u32)> = creatures.into_iter().map(|id| (item.object, Target::Object(id), item.x)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], sudden_demise_deals_x_to_each_creature_of_the_chosen_color),
    ..oracle::SUDDEN_DEMISE
};
