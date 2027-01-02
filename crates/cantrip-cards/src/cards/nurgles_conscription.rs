use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put target creature card from an opponent's graveyard onto the battlefield tapped under your control, then exile that
/// player's graveyard." (CR 110.2a, 404.1, 608.2c): "that player" is the card's owner, whose graveyard it was in (CR 400.3);
/// a card that stayed there is exiled with the rest.
fn conscript(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let opponent = g.obj(card).owner;
    g.put_onto_battlefield(card, item.controller, true)?;
    g.end_sentence();
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(opponent).collect();
    g.exile_all(&graveyard);
    Ok(())
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::CREATURE_CARD_IN_AN_OPPONENTS_GRAVEYARD], conscript), ..oracle::NURGLES_CONSCRIPTION };
