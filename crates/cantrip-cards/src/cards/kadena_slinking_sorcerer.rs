use cantrip_api::*;
use cantrip_mechanics::{effects, face_down, triggers};
use cantrip_oracle as oracle;

/// "The first face-down creature spell you cast each turn costs {3} less to cast" (CR 601.2f, 118.7a): a face-down creature spell cast
/// before Kadena came under your control this turn was the first.
fn first_face_down_creature_spell_costs_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if player == q.controller(source) && face_down::first_creature_spell_you_cast_this_turn(q, spell, player) => CostDelta::less(3),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[first_face_down_creature_spell_costs_less],
    abilities: &[triggered(
        when_asked(EventMask::ENTERED_FACE_DOWN, triggers::face_down_creature_you_control_enters),
        |g, item| effects::draw(g, item, 1),
        "Whenever a face-down creature you control enters, draw a card.",
    )],
    ..oracle::KADENA_SLINKING_SORCERER
};
