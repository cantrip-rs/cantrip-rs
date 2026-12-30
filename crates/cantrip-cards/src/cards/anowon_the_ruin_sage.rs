use cantrip_api::*;
use cantrip_mechanics::{each_player_sacrifices, lands, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Each player sacrifices a non-Vampire creature of their choice" (CR 101.4, 701.21a): each chooses in turn order, all are
/// sacrificed together; a player with only Vampires, or no creatures, sacrifices nothing. The type is read through the words
/// of Anowon's text (CR 612.2).
fn each_player_sacrifices_a_non_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    each_player_sacrifices(g, item.object, 1, |q, id| {
        targets::creature_not_of_subtype::<{ lands::sub(Subtype::Vampire) }>(q, &asker, Target::Object(id))
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        each_player_sacrifices_a_non_vampire,
        "At the beginning of your upkeep, each player sacrifices a non-Vampire creature of their choice.",
    )],
    ..oracle::ANOWON_THE_RUIN_SAGE
};
