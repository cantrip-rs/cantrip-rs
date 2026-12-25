use cantrip_api::*;
use cantrip_mechanics::{hand, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent reveals their hand and you choose a nonland card from it. Exile that card until this
/// creature leaves the battlefield." (CR 701.20a, 701.13a, 610.3): the card returns once this creature leaves. Nothing happens if the opponent
/// is no longer a legal target (CR 608.2b).
fn reveal_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::exile_chosen_from_revealed_hand_until_source_leaves(g, item, opponent, "nonland", |q, c| !q.chars(c).is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_and_exile,
        "When this creature enters, target opponent reveals their hand and you choose a nonland card from it. Exile that card until this creature leaves the battlefield.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::BRAIN_MAGGOT
};
