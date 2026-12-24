use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a noncreature card from it. That player discards that card." (CR 701.9, 608.2d):
/// the hand is revealed and the card is discarded only if the chooser picked one; a hand with no noncreature card asks nothing.
fn reveal_hand_discard_noncreature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_from_revealed_hand_of_kind(g, item, opponent, Purpose::TakeFromHand, "noncreature", |q, c| {
        !q.chars(c).is(CardType::Creature)
    })?;
    Ok(())
}

static MODES: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    mode(reveal_hand_discard_noncreature, "Target opponent reveals their hand. You choose a noncreature card from it. That player discards that card.")
        .targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODES,
        "When this creature enters, choose one — Return target creature card from your graveyard to your hand; or Target opponent reveals their hand. You choose a noncreature card from it. That player discards that card.",
    )],
    ..oracle::ENTOMBER_EXARCH
};
