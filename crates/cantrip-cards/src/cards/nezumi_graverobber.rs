use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target card from an opponent's graveyard. If no cards are in that graveyard, flip this creature" (CR 608.2c, 710.4): the
/// graveyard is the target card's owner's, read before the card leaves it, and the flip is counted after the exile.
fn exile_card_then_flip_if_its_graveyard_is_empty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(card).owner;
    effects::exile_first_target(g, item)?;
    if g.state().graveyard_cards(owner).next().is_none() {
        effects::flip_self(g, item)?;
    }
    Ok(())
}

/// Nighteyes the Desecrator, the flipped half (CR 710.1b): "{4}{B}: Put target creature card from a graveyard onto the battlefield under
/// your control".
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{B}"),
        effects::return_first_target_to_battlefield,
        "{4}{B}: Put target creature card from a graveyard onto the battlefield under your control.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::NIGHTEYES_THE_DESECRATOR
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}"),
        exile_card_then_flip_if_its_graveyard_is_empty,
        "{1}{B}: Exile target card from an opponent's graveyard. If no cards are in that graveyard, flip this creature.",
    )
    .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD])],
    flip: Some(&FLIPPED),
    ..oracle::NEZUMI_GRAVEROBBER
};
