use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Red creature spells you cast cost {1} less to cast" (CR 601.2f, 118.7a): a creature spell of the source's controller that is red
/// as it is cast, the color read through the words of the source's text (CR 612). Only the generic part is reduced.
fn red_creature_spells_you_cast_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let chars = q.chars(spell);
    if player == q.controller(source) && chars.is(CardType::Creature) && chars.colors.has(q.words(source).color(Color::Red)) {
        CostDelta::less(1)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[red_creature_spells_you_cast_cost_one_less],
    abilities: &[triggered(
        triggers::CREATURE_SPELL_YOU_CAST,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "Whenever you cast a creature spell, you may discard a card. If you do, draw a card.",
    )],
    ..oracle::HAZORETS_MONUMENT
};
