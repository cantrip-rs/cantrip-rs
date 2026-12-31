use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature you attacked with this turn." (CR 601.2f, 118.7a, 508.1a): the
/// creatures declared as attackers this turn, those gone since included; generic mana only.
fn cheaper(q: &dyn Query, _: ObjectId, you: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(history::creatures_attacked_with(q, you) as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cheaper],
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, draw a card.")],
    ..oracle::SEARCH_PARTY_CAPTAIN
};
