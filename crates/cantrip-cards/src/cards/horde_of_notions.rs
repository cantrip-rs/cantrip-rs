use cantrip_api::*;
use cantrip_mechanics::{play_during_resolution, targets};
use cantrip_oracle as oracle;

const PLAY: Question = Question::new(
    "PlayFromGraveyard",
    "play {source} without paying its mana cost?",
    "A land uses your land play this turn. If you don't, it stays in your graveyard",
    "Play it",
    "Don't play",
);

/// "Target Elemental card from your graveyard" (CR 115.1, 205.3): a card of any card type with the creature type.
fn elemental_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Elemental])
}

/// "You may play target Elemental card from your graveyard without paying its mana cost." (CR 305.1-3, 118.9, 608.2g): a land is played
/// only on your turn with a land play left; a spell is cast as this resolves, for no other alternative cost, additional costs paid
/// and X 0 (CR 107.3b).
fn play_the_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let terms = CastTerms { instead: Some(ManaCost::ZERO), caster: Some(you), ..CastTerms::default() };
    play_during_resolution::may_play(g, you, card, terms, true, Purpose::Ask(&PLAY))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}{U}{B}{R}{G}"),
        play_the_elemental,
        "{W}{U}{B}{R}{G}: You may play target Elemental card from your graveyard without paying its mana cost.",
    )
    .targets(&[target(elemental_card_in_your_graveyard)])],
    ..oracle::HORDE_OF_NOTIONS
};
