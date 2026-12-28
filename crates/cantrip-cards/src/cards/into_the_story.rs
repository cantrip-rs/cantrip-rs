use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if an opponent has seven or more cards in their graveyard." (CR 601.2f, 118.7a, 404.1):
/// judged as the cost is determined; generic mana only, and once however many opponents have that many (the ruling).
fn less_if_an_opponent_has_seven(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let big = q.state().opponents(player).any(|opponent| q.state().graveyard_cards(opponent).count() >= 7);
    if big { CostDelta::less(3) } else { CostDelta::NONE }
}

/// "Draw four cards." (CR 121.1).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_if_an_opponent_has_seven],
    spell: spell(&[], |g, item| effects::draw(g, item, 4)),
    ..oracle::INTO_THE_STORY
};
