use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Creature spells you cast cost {1} less to cast for each 1 life your opponents have lost this turn." (CR 601.2f, 118.7a):
/// the life lost, whatever was gained since, of every opponent there has been (rulings, 2020-11-10); generic mana only.
fn your_creature_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) || !q.chars(spell).is(CardType::Creature) {
        return CostDelta::NONE;
    }
    CostDelta::less(history::life_lost_by_opponents_this_turn(q.state(), q.history(), player))
}

pub static CARD: CardDef = CardDef {
    // "You can't cast Rakdos unless an opponent lost life this turn" (CR 601.3).
    cast_only_if: Some(history::an_opponent_lost_life),
    cost_changes: &[your_creature_spells_cost_less],
    ..oracle::RAKDOS_LORD_OF_RIOTS
};
