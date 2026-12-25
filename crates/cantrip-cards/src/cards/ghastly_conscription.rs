use cantrip_api::*;
use cantrip_mechanics::{manifest, targets};
use cantrip_oracle as oracle;

/// "Exile all creature cards from target player's graveyard in a face-down pile, shuffle that pile, then manifest those cards" (CR
/// 406.3, 701.40a): under this spell's controller's control, whoever owns them (CR 110.2a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    manifest::exile_in_a_shuffled_pile_then_manifest(g, item.controller, &creatures)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::GHASTLY_CONSCRIPTION };
