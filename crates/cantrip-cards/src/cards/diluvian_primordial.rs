use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target instant or sorcery card from that player's graveyard": a card in the graveyard of the opponent the slot is for (CR 601.2c).
fn instant_or_sorcery_card_in_that_players_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!((t, q.slot_opponent()), (Target::Object(id), Some(opponent))
        if targets::card_in_graveyard(q, t, &[CardType::Instant, CardType::Sorcery]) && q.obj(id).zone == Zone::graveyard(opponent))
}

/// "For each opponent, you may cast up to one target instant or sorcery card from that player's graveyard without paying its mana
/// cost. If a spell cast this way would be put into a graveyard, exile it instead" (CR 608.2b, 608.2g, 118.9, 614.1a): the targets still
/// legal are offered one at a time, in the order the caster likes, and cast as this resolves, so all are on the stack before any of
/// them resolves.
fn cast_each_target_free_exiling_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), exile_instead: ExileInstead::Spell, ..CastTerms::default() };
    choose::cast_up_to_among(g, item.controller, item.object, Purpose::CastFree, &cards, cards.len(), terms, |_, _, _| true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        cast_each_target_free_exiling_it,
        "When this creature enters, for each opponent, you may cast up to one target instant or sorcery card from that player's graveyard without paying its mana cost. If a spell cast this way would be put into a graveyard, exile it instead.",
    )
    .targets(&[target(instant_or_sorcery_card_in_that_players_graveyard)
        .between(0, TargetSpec::EACH_OPPONENT)
        .labelled("Instant or sorcery card in {player}'s graveyard")])],
    ..oracle::DILUVIAN_PRIMORDIAL
};
