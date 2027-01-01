use cantrip_api::*;
use cantrip_mechanics::choose_color;
use cantrip_oracle as oracle;

/// "Return all permanents of the color of your choice to their owners' hands." (CR 105.2, 400.3, 608.2d): the color is chosen as
/// the spell resolves, and every permanent that has it then, among the colors it has, returns at once.
fn return_the_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    let chosen: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).colors.has(color)).collect();
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_the_chosen_color), ..oracle::WASH_OUT };
