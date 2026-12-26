use cantrip_api::*;
use cantrip_mechanics::flashback;
use cantrip_oracle as oracle;

/// "During your turn, each instant and sorcery card in your graveyard has flashback. Its flashback cost is equal to its mana cost" (CR
/// 702.34a, 113.6): only while its controller is the active player. The card is judged as the spell it would be cast as (CR 601.3e), and
/// the cost is that face's.
fn flashback_during_your_turn(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let c = q.chars(card);
    let given = player == asker.controller && q.state().turn.active == asker.controller && (c.is(CardType::Instant) || c.is(CardType::Sorcery));
    given.then(|| Cost::mana(q.card(c.card).cost))
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[flashback::granted_for_its_mana_cost("Flashback", flashback_during_your_turn)],
    ..oracle::RETURN_THE_PAST
};
