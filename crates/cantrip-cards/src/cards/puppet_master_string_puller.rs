use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you attack, goad target creature an opponent controls. It can't block this turn." (CR 508.1m, 701.15a, 509.1b): the
/// creature is goaded by the controller until their next turn (`goad::goad`) and, as the same target, can't block this turn
/// (`effects::first_target_cant_block_this_turn`). An illegal target, checked as the ability resolves (CR 608.2b), does neither.
fn goad_and_it_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    goad::goad(g, item, creature);
    g.end_sentence();
    effects::first_target_cant_block_this_turn(g, item)
}

/// "Whenever one or more goaded creatures deal combat damage to one of your opponents" (CR 603.2c): one trigger for each opponent the
/// batch damaged (`batch_by_data`).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_ATTACK, goad_and_it_cant_block, "Whenever you attack, goad target creature an opponent controls. It can't block this turn.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(
            triggers::GOADED_CREATURE_DEALS_COMBAT_DAMAGE_TO_ONE_OF_YOUR_OPPONENTS,
            tokens::create_a_treasure,
            "Whenever one or more goaded creatures deal combat damage to one of your opponents, create a Treasure token.",
        )
        .once_per_batch()
        .batch_by_data(),
    ],
    ..oracle::PUPPET_MASTER_STRING_PULLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
