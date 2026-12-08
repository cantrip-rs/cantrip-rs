use cantrip_api::*;
use cantrip_mechanics::effects::{self, may_return_first_target_to_hand};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{THIS_DIES, THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ExileGreenwarden", "exile Greenwarden of Murasa to return the target card to your hand?", "The target card returns to your hand", "Exile it", "Don't");

/// "When this creature dies, you may exile it. If you do, return target card from your graveyard to your hand." (CR 603.10a,
/// 608.2b, 400.7, 118.12): with its target gone the ability is not resolved at all (the core's check), so the Greenwarden cannot be
/// exiled either; otherwise the Greenwarden, as the card it became in the graveyard, may be exiled - not if it has already left it (CR 400.7), nor a token,
/// which ceased to exist - and only if the player chose to (CR 118.12) does the target return to hand. The target may be the
/// Greenwarden itself; once exiled it is no longer in the graveyard, so nothing returns.
fn exile_it_to_return_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // Read before the exile: the target may be the Greenwarden itself.
    let target = targets::object(g, item, 0);
    // Not asked once the card is no longer in the graveyard (CR 608.2d).
    if effects::may_exile_it(g, item, &ASK)? {
        if let Some(target) = target {
            g.return_to_hand(&[target]);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, may_return_first_target_to_hand, "When this creature enters, you may return target card from your graveyard to your hand.")
            .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
        triggered(THIS_DIES, exile_it_to_return_a_card, "When this creature dies, you may exile it. If you do, return target card from your graveyard to your hand.")
            .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::GREENWARDEN_OF_MURASA
};
