use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, effects, targets};
use cantrip_oracle as oracle;

/// Rise: "Return target creature card from a graveyard and target creature on the battlefield to their owners' hands."
pub static RISE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD, targets::CREATURE], effects::return_each_target_to_hand),
    ..oracle::RISE
};

/// "Target player reveals two cards at random from their hand, then discards each nonland card revealed this way" (CR 701.20a,
/// 701.9a): both cards if there are only two or fewer, and a revealed land stays in hand.
fn fall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, player, 2);
    g.reveal(player, &shown);
    let nonland: Vec<ObjectId> = shown.into_iter().filter(|&card| !g.chars(card).is(CardType::Land)).collect();
    g.discard_revealed(&nonland);
    Ok(())
}

pub static FALL: CardDef = CardDef { spell: spell(&[targets::PLAYER], fall), ..oracle::FALL };

pub static CARD: CardDef = CardDef { split: Some((&RISE, &FALL)), ..oracle::RISE_FALL };

pub static EXTRA: &[&CardDef] = &[&RISE, &FALL];
