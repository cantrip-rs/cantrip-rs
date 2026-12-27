use cantrip_api::*;
use cantrip_mechanics::{choose, devoid, effects, select, targets, tokens};
use cantrip_oracle as oracle;

/// "Target opponent exiles a card from their graveyard" (CR 608.2d, 701.13a): the opponent chooses exactly one card of their own
/// graveyard, if they have one, and it is exiled. No later ability returns it, so nothing links it to this spell.
fn target_opponent_exiles_a_card_from_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let graveyard = g.state().graveyard_cards(opponent).collect();
    let chosen = choose::select(g, opponent, item.object, Purpose::Exile, graveyard, select::cards(select::exactly(1)))?;
    g.exile_all(&chosen);
    Ok(())
}

/// "Target opponent exiles a card from their graveyard. You create a 1/1 colorless Eldrazi Scion creature token. Draw a card." in
/// that order (CR 608.2c): the opponent's exile first, then the token, then the draw.
fn exile_a_card_then_create_a_scion_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_opponent_exiles_a_card_from_their_graveyard(g, item)?;
    tokens::create_eldrazi_scions::<1>(g, item)?;
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::OPPONENT], exile_a_card_then_create_a_scion_and_draw),
    ..oracle::GRAVE_BIRTHING
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
