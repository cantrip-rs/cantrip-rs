use cantrip_api::*;
use cantrip_mechanics::{library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Demonlord Belzenlok enters, exile cards from the top of your library until you exile a nonland card, then put that card
/// into your hand. If the card's mana value is 4 or greater, repeat this process. Demonlord Belzenlok deals 1 damage to you for
/// each card put into your hand this way." Each pass walks the library to its first nonland card (CR 701.13a) and puts it into
/// hand; a library with no nonland card left ends the process. The mana value is read as the card is found, before it moves (CR 202.3).
/// The damage is dealt once, after the whole process, 1 for each card that arrived in hand (CR 120.3).
fn exile_cards_into_hand_until_a_small_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut put_into_hand = 0;
    loop {
        let (_, hit) = library::exile_until_nonland(g, item.controller, None, &|_, _| true);
        let Some(card) = hit else { break };
        let mana_value = g.mana_value(card);
        put_into_hand += g.return_to_hand(&[card]).len() as u32;
        if mana_value < 4 {
            break;
        }
    }
    g.damage(item.object, Target::Player(item.controller), put_into_hand);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_cards_into_hand_until_a_small_one,
        "When Demonlord Belzenlok enters, exile cards from the top of your library until you exile a nonland card, then put that card into your hand. If the card's mana value is 4 or greater, repeat this process. Demonlord Belzenlok deals 1 damage to you for each card put into your hand this way.",
    )],
    ..oracle::DEMONLORD_BELZENLOK
};
