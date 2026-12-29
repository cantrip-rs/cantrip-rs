use cantrip_api::*;
use cantrip_mechanics::{fabricate, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

/// "Target opponent loses life equal to this creature's power" (CR 119.3): the power the Master has as the trigger resolves, or as
/// it last was on the battlefield (CR 608.2h, 113.7a); a power of 0 or less loses nothing (CR 107.1b).
fn target_opponent_loses_life_equal_to_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let life = targets::power_or_last_known(g, item.object);
    g.lose_life(opponent, life);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        fabricate::TRIGGER_3,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::type_you_control_to_graveyard::<{ CardType::Artifact as u8 }>),
            target_opponent_loses_life_equal_to_this_power,
            "Whenever an artifact you control is put into a graveyard from the battlefield, target opponent loses life equal to this creature's power.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::MARIONETTE_MASTER
};
