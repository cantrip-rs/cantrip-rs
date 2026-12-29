use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature card with mana value X or less from your graveyard" (CR 115.1, 202.3, 107.3a).
fn creature_card_up_to_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.filter)(q, asker, t) && t.object().is_some_and(|id| targets::mana_value_is_x_or_less(q, id))
}

/// "Target player loses X life." (CR 119.3)
fn lose_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.lose_life(player, item.x as i32);
    }
    Ok(())
}

/// "Target creature gets -X/-X until end of turn."
fn shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, -(item.x as i32), -(item.x as i32));
    }
    Ok(())
}

/// "Up to X target creatures gain fear until end of turn." (CR 611.2c, 702.36): those still legal, at once.
fn gain_fear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    instruction(g, |g| {
        for creature in creatures {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Fear);
        }
    });
    Ok(())
}

/// "Choose two —" (CR 700.2, 700.2d): two different modes, carried out in the order printed (CR 608.2c), each with its own
/// target, X announced before the targets (CR 601.2b-c).
static MODAL: ModalDef = modes(&[
    mode(lose_x_life, "Target player loses X life.").targets(&[targets::PLAYER]),
    mode(effects::return_first_target_to_battlefield, "Return target creature card with mana value X or less from your graveyard to the battlefield.")
        .targets(&[target(creature_card_up_to_x)]),
    mode(shrink, "Target creature gets -X/-X until end of turn.").targets(&[targets::CREATURE]),
    mode(gain_fear, "Up to X target creatures gain fear until end of turn.").targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)]),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), late_targets: true, ..oracle::PROFANE_COMMAND };
