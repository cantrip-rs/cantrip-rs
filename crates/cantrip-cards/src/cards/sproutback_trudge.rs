use cantrip_api::*;
use cantrip_mechanics::{history, play_during_resolution, triggers};
use cantrip_oracle as oracle;

const PLAY: Question = Question::new(
    "PlayFromGraveyard",
    "cast {source} from your graveyard?",
    "Its costs are paid, less the life you gained this turn",
    "Cast it",
    "Don't cast",
);

/// "This spell costs {X} less to cast, where X is the amount of life you gained this turn" (CR 601.2f, 118.7a): counted as the spell
/// is cast, from the history of the player casting it. Generic mana only, never below zero.
fn less_for_life_gained_this_turn(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.history().life_gained(player))
}

/// "You may cast this creature from your graveyard" (CR 601.2, 608.2g): cast as this ability resolves, its costs paid
/// (`less_for_life_gained_this_turn`), with the timing a spell has while an effect resolves.
fn may_cast_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let terms = CastTerms { caster: Some(item.controller), ..CastTerms::default() };
    play_during_resolution::may_play(g, item.controller, item.object, terms, false, Purpose::Ask(&PLAY))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_life_gained_this_turn],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        may_cast_from_your_graveyard,
        "At the beginning of your end step, if you gained life this turn, you may cast this creature from your graveyard.",
    )
    // The intervening "if" (CR 603.4): asked as the step begins and again as the ability resolves.
    .condition(history::you_gained_life_this_turn)
    // Its text says it is cast from the graveyard, so the trigger functions only there (CR 113.6b).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::SPROUTBACK_TRUDGE
};
