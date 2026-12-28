use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "Draw cards equal to the number of Zombies you control or the number of Zombie cards in your graveyard, whichever is
/// greater." (CR 608.2h): both counted as this resolves. "Zombie" is a word of this card's text (CR 612.2).
fn draw_the_greater_number_of_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let controlled = permanents_with_subtype_you_control(g, item.controller, zombie);
    let buried = g.state().graveyard_cards(item.controller).filter(|&card| g.chars(card).has_subtype(zombie)).count();
    effects::draw(g, item, controlled.max(buried) as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        draw_the_greater_number_of_zombies,
        "When this creature enters, draw cards equal to the number of Zombies you control or the number of Zombie cards in your graveyard, whichever is greater.",
    )],
    ..oracle::PROPHET_OF_THE_SCARAB
};
