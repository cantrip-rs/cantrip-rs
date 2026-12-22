use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, the_ring, triggers};
use cantrip_oracle as oracle;

/// "Target permanent card in your graveyard that was put there from the battlefield this turn" (CR 115.1, 400.7): the object in the
/// graveyard is the one that move made, so a card that went there on an earlier turn, or from anywhere else, is no target.
fn permanent_card_put_there_from_the_battlefield_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_card_in_your_graveyard(q, asker, t)
        && matches!(t, Target::Object(id) if history::put_into_graveyard_from_battlefield_this_turn(q, asker.controller).contains(&id))
}

/// "Choose up to one target permanent card in your graveyard that was put there from the battlefield this turn. Return it to your
/// hand. Then the Ring tempts you." (CR 608.2b, 701.54a): the Ring tempts you even when no target is chosen. If the one chosen card
/// is no longer a legal target the ability does not resolve, so the Ring does not tempt (CR 608.2b).
fn return_it_to_hand_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        return_it_to_hand_then_the_ring_tempts_you,
        "When Samwise enters, choose up to one target permanent card in your graveyard that was put there from the battlefield this turn. Return it to your hand. Then the Ring tempts you.",
    )
    .targets(&[up_to_one(permanent_card_put_there_from_the_battlefield_this_turn)])],
    ..oracle::SAMWISE_THE_STOUTHEARTED
};
