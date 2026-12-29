use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Exile all creature cards from target player's graveyard. You gain 3 life for each card exiled this way." (CR 406.2, 608.2c):
/// the creature cards there as the spell resolves leave together, and each that reached exile counts.
fn incursion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let exiled = g.exile_all(&creatures);
    g.end_sentence();
    let count = library::still_exiled(g, &exiled).len() as i32;
    g.gain_life(item.controller, 3 * count);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], incursion), ..oracle::CRYPT_INCURSION };
