use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature of their choice" (CR 701.21a, 101.4), then "you return up to one target creature card
/// from your graveyard to your hand" (CR 115.6): the sacrifices happen whether or not a card is targeted, and a targeted card is
/// returned without a further question.
fn edict_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    effects::return_first_target_to_hand(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        edict_then_return,
        "At the beginning of your end step, if you gained life this turn, each opponent sacrifices a creature of their choice and you return up to one target creature card from your graveyard to your hand.",
    )
    .condition(history::you_gained_life_this_turn)
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()])],
    ..oracle::WITCH_OF_THE_MOORS
};
