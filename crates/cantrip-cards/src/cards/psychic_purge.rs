use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Psychic Purge deals 1 damage to any target" (CR 120.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    Ok(())
}

/// "When a spell or ability an opponent controls causes you to discard this card" (CR 701.9a, 609.1, 113.6k): the discard of
/// this card, wherever it ends, by an effect of a spell or ability of an opponent of the player discarding it; a discard paid as a cost, or the
/// cleanup step's, has no effect causing it (`Query::effect_controller`). "That player" is the controller of that spell or ability.
fn an_opponent_makes_you_discard_this(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Discarded { player, card, .. } if *card == source => {
            let by = q.effect_controller()?;
            q.state().opponents(*player).any(|opponent| opponent == by).then(|| Fired::about(Target::Player(by))).flatten()
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    abilities: &[triggered(
        when(EventMask::DISCARDED, an_opponent_makes_you_discard_this),
        effects::that_player_loses_life::<5>,
        "When a spell or ability an opponent controls causes you to discard this card, that player loses 5 life.",
    )
    .functions_in(WHERE_A_DISCARD_ENDS)],
    ..oracle::PSYCHIC_PURGE
};
