use cantrip_api::*;
use cantrip_mechanics::{effects, library::object_has_name, top_of_library};
use cantrip_oracle as oracle;

/// "{T}: Choose a creature card name. Reveal the top four cards of your library and put all of them with that name into your
/// hand. Put the rest into your graveyard." (CR 201.4, 608.2c): the name is chosen as the ability resolves, the four are
/// revealed, the ones with that name go to the hand revealed, and the rest go to the graveyard.
fn choose_a_creature_name_and_take_the_matches(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let kind = NameKind { types: TypeSet::of(&[CardType::Creature]), ..NameKind::ANY };
    let Some(name) = effects::name_a_card(g, item, kind, None)? else { return Ok(()) };
    let top = top_of_library(g, you, 4);
    g.reveal(you, &top);
    let matches: Vec<ObjectId> = top.iter().copied().filter(|&c| object_has_name(g, c, name)).collect();
    let rest: Vec<ObjectId> = top.iter().copied().filter(|c| !matches.contains(c)).collect();
    g.return_to_hand_revealed(&matches);
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, choose_a_creature_name_and_take_the_matches, "{T}: Choose a creature card name. Reveal the top four cards of your library and put all of them with that name into your hand. Put the rest into your graveyard.")],
    ..oracle::WOOD_SAGE
};
