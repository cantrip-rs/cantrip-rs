use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects};
use cantrip_oracle as oracle;

/// "Destroy all creatures of the creature type of your choice." (CR 701.8a, 608.2d): the spell's controller chooses the type as it
/// resolves; then every creature of that type on the battlefield, whoever controls it, is destroyed at once.
fn destroy_all_creatures_of_a_chosen_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).has_subtype(chosen)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_of_a_chosen_type),
    ..oracle::EXTINCTION
};
