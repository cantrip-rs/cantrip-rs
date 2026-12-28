use cantrip_api::*;
use cantrip_mechanics::{hand, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate" (CR 701.16a): one Clue for its controller.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "Whenever this creature deals damage to one or more creatures" (CR 603.2c): the damage it deals at one time to several creatures is
/// one trigger (`.once_per_batch()`).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_a_creature),
            investigate,
            "Whenever this creature deals damage to one or more creatures, investigate.",
        )
        .once_per_batch(),
        triggered(
            triggers::EACH_END_STEP,
            hand::may_put_a_creature_card_onto_battlefield,
            "At the beginning of each end step, if you sacrificed three or more Clues this turn, you may put a creature card from your hand onto the battlefield.",
        )
        .condition(history::you_sacrificed_three_clues_this_turn),
    ],
    ..oracle::BRIARBRIDGE_PATROL
};

/// Investigate makes Clues, so the card carries the Clue token.
pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
