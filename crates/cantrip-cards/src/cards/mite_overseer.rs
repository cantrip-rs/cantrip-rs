use cantrip_api::*;
use cantrip_mechanics::{
    statics::{have_first_strike, plus_pt, your_creature_tokens},
    tokens,
};
use cantrip_oracle as oracle;

/// "During your turn, creature tokens you control get +1/+0 and have first strike" (CR 604.1): one static ability, one
/// effect in two layers (CR 613.6), first strike in layer 6 (CR 613.1f) and +1/+0 in layer 7c (CR 613.4c) to the same tokens.
const TEXT: &str = "During your turn, creature tokens you control get +1/+0 and have first strike.";

/// A creature token this creature's controller controls, during that player's turn (CR 102.1).
fn your_creature_tokens_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(source) == q.state().turn.active && your_creature_tokens(q, source, affected, so_far)
}

/// "{3}{W/P}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and 'This token can't block.'" (CR 602.2,
/// 111.1). {W/P} is paid with {W} or 2 life (CR 107.4f).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{W/P}"),
        tokens::create_phyrexian_mites::<1>,
        "{3}{W/P}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\" (Players dealt combat damage by it also get a poison counter. {W/P} can be paid with either {W} or 2 life.)",
    )],
    statics: &[
        static_ability(Layer::Ability, your_creature_tokens_during_your_turn, have_first_strike, TEXT),
        static_ability(Layer::PtModify, your_creature_tokens_during_your_turn, plus_pt::<1, 0>, TEXT).continues(),
    ],
    ..oracle::MITE_OVERSEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
