use cantrip_api::*;
use cantrip_mechanics::{hand, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent reveals their hand. You choose an artifact, instant, or sorcery card from it and exile
/// that card." (CR 701.20a, 701.13a): the chosen card is exiled. Nothing happens if the opponent is no longer a legal target (CR 608.2b).
fn reveal_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::exile_chosen_from_revealed_hand_of_kind(g, item, opponent, "artifact, instant, or sorcery", |q, c| {
        let chars = q.chars(c);
        chars.is(CardType::Artifact) || chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_and_exile,
        "When this creature enters, target opponent reveals their hand. You choose an artifact, instant, or sorcery card from it and exile that card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::NIMBLE_LARCENIST
};
