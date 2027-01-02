use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Kagha gains deathtouch until end of turn. Mill two cards." (CR 611.2a, 701.17a): two sentences, the mill happening though
/// Kagha has left.
fn deathtouch_then_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_deathtouch(g, item)?;
    g.end_sentence();
    g.mill(item.controller, 2);
    Ok(())
}

/// "Once during each of your turns, you may play a land or cast a permanent spell from among cards in your graveyard that were
/// put there from your library this turn." (CR 601.3, 305.1, 604): a permission for the card's own costs, on its controller's
/// turn, for a card that came to their graveyard from their library this turn and has not moved since (CR 400.7). One use of
/// either, by this Kagha, spends it; a land or spell played by another permission doesn't (the ruling).
fn from_the_milled(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller
        || q.state().turn.active != player
        || history::permission_used_this_turn(q, asker)
        || !history::put_into_graveyard_from_library_this_turn(q, player).contains(&card)
    {
        return None;
    }
    let c = q.chars(card);
    if c.is(CardType::Land) {
        return Some(Cost::NONE);
    }
    if c.is(CardType::Instant) || c.is(CardType::Sorcery) {
        return None;
    }
    Some(Cost::mana(q.card(c.card).cost))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        deathtouch_then_mill,
        "Whenever Kagha attacks, it gains deathtouch until end of turn. Mill two cards.",
    )],
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may play a land or cast a permanent spell from among cards in your graveyard that were put there from your library this turn.",
        cost: from_the_milled,
        lands: true,
        permission: true,
        ..GrantedWay::CAST
    }],
    ..oracle::KAGHA_SHADOW_ARCHDRUID
};
