use cantrip_api::*;
use cantrip_mechanics::{commander, effects};
use cantrip_oracle as oracle;

/// "As long as you control your commander, activated abilities of cards in your graveyard cost {2} less to activate. This effect can't
/// reduce the mana in that ability's activation cost to less than one mana" (CR 601.2f, 602.2b, 118.7, 903.3): of the generic mana
/// only, together with every other change.
fn graveyard_abilities_cost_two_less(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let you = q.controller(source);
    match costed {
        Costed::Ability(card, ..) if q.obj(card).zone == Zone::graveyard(you) && commander::you_control_your_commander(q, &Asker::spell(source, you)) => {
            CostDelta::less_to_one(2)
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[graveyard_abilities_cost_two_less],
    abilities: &[ability(cost("{3}").and(TAP), effects::you_mill::<3>, "Translocation Protocols \u{2014} {3}, {T}: Mill three cards.")],
    ..oracle::CONVERGENCE_OF_DOMINION
};
