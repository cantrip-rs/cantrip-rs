use cantrip_api::*;
use cantrip_mechanics::{chosen_type, library, triggers};
use cantrip_oracle as oracle;

/// "Choose a creature type. Shuffle all creature cards of that type from your graveyard into your library" (CR 608.2d, 701.24a,
/// 205.3m), this one among them if it is there and has the type.
fn choose_creature_type_shuffle_those_from_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| {
            let chars = g.chars(card);
            chars.is(CardType::Creature) && chars.has_subtype(chosen)
        })
        .collect();
    library::shuffle_cards_into_library(g, you, &cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        choose_creature_type_shuffle_those_from_graveyard,
        "When this creature dies, choose a creature type. Shuffle all creature cards of that type from your graveyard into your library.",
    )],
    ..oracle::ELVISH_SOULTILLER
};
