use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// "During your turn, creature tokens you control" (CR 613.4c): `statics::your_creature_tokens`, only while it is Prava's
/// controller's turn.
fn your_creature_tokens_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(source) == q.state().turn.active && statics::your_creature_tokens(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{W}"), tokens::create_a_soldier, "{3}{W}: Create a 1/1 white Soldier creature token.")],
    statics: &[static_ability(
        Layer::PtModify,
        your_creature_tokens_during_your_turn,
        statics::plus_pt::<1, 4>,
        "During your turn, creature tokens you control get +1/+4.",
    )],
    ..oracle::PRAVA_OF_THE_STEEL_LEGION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
