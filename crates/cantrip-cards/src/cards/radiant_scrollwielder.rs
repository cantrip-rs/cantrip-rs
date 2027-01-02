use cantrip_api::*;
use cantrip_mechanics::{library, statics::{INSTANT_OR_SORCERY, have_lifelink, your_spells_of_types}, triggers};
use cantrip_oracle as oracle;

/// "Exile an instant or sorcery card at random from your graveyard. You may cast it this turn. If a spell cast this way would be put into
/// your graveyard, exile it instead." (CR 601.3, 614.1a): the cards are those there as it resolves; the cast is for the card's costs, at
/// the time its type allows (the ruling).
fn exile_one_at_random_and_you_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let cards: Vec<ObjectId> = cards.into_iter().filter(|&card| library::instant_or_sorcery_card(g, card)).collect();
    let Some(card) = library::random_of(g, &cards) else { return Ok(()) };
    let exiled = g.exile(card);
    g.end_sentence();
    g.allow_play(exiled, you, PlayGrant { expiry: Expiry::EndOfTurn, exile_instead: ExileInstead::Spell, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_spells_of_types::<INSTANT_OR_SORCERY>,
        have_lifelink,
        "Instant and sorcery spells you control have lifelink.",
    )
    .everywhere()],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        exile_one_at_random_and_you_may_cast_it,
        "At the beginning of your upkeep, exile an instant or sorcery card at random from your graveyard. You may cast it this turn. If a spell cast this way would be put into your graveyard, exile it instead.",
    )],
    ..oracle::RADIANT_SCROLLWIELDER
};
