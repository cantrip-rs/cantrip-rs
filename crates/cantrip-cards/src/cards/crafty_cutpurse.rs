use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn tokens_under_an_opponent(_: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::TokenCreation(t) if t.controller != asker.controller)
}

fn created_under_your_control(_: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    let Proposal::TokenCreation(t) = proposal else { return };
    t.controller = asker.controller;
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        replacements::make_replacement_this_turn,
        "When this creature enters, each token that would be created under an opponent's control this turn is created under your control instead.",
    )],
    granted_replacements: &[granted_replacement(
        ReplacementKind::TokenCreation,
        tokens_under_an_opponent,
        created_under_your_control,
        "created under your control instead",
    )
    .of_whose_control()
    .text("each token that would be created under an opponent's control this turn is created under your control instead.")],
    ..oracle::CRAFTY_CUTPURSE
};
