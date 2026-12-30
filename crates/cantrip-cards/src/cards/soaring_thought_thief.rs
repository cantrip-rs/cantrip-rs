use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as an opponent has eight or more cards in their graveyard, Rogues you control" (CR 404.1, 613.4c): any one opponent, and
/// once however many of them do (the ruling); this creature is a Rogue itself.
fn rogues_while_an_opponent_has_eight(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    statics::your_of_subtype::<{ lands::sub(Subtype::Rogue) }>(q, source, affected, so_far)
        && state.opponents(state.obj(source).controller).any(|p| state.graveyard_cards(p).count() >= 8)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        rogues_while_an_opponent_has_eight,
        statics::plus_pt::<1, 0>,
        "As long as an opponent has eight or more cards in their graveyard, Rogues you control get +1/+0.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Rogue) }>),
        effects::each_opponent_mills::<2>,
        "Whenever one or more Rogues you control attack, each opponent mills two cards.",
    )
    .once_per_batch()],
    ..oracle::SOARING_THOUGHT_THIEF
};
