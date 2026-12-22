use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction, triggers};
use cantrip_oracle as oracle;

/// Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery spell from your graveyard. If an instant or
/// sorcery spell cast this way would be put into your graveyard, exile it instead. Nothing is asked when no card there
/// can be cast.
fn recast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    // "An artifact, instant, or sorcery spell": the spell the card would be cast as is judged, with every effect that would apply to
    // it on the stack (CR 601.3e, `Game::chars_as_cast`).
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::Cast,
        &graveyard,
        1,
        CastTerms { exile_instead: ExileInstead::InstantOrSorcery, ..CastTerms::default() },
        |g, card, w| {
            let spell = g.chars_as_cast(card, w.way, you);
            spell.is(CardType::Artifact) || spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
        },
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, recast, "Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery spell from your graveyard. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead.")],
    cost_changes: &[cost_reduction::spells_you_cast_from_outside_your_hand_cost_less::<1>],
    ..oracle::BILBO_THIEF_IN_THE_NIGHT
};
