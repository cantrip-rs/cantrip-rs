use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, pump, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gains trample and gets +X/+X, where X is the number of creatures you control." (CR
/// 611.2a): X is counted once, as Appeal resolves, and does not change later in the turn (CR 608.2h, the ruling).
fn appeal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = creatures_you_control(g, item.controller) as i32;
    instruction(g, |g| {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static APPEAL: CardDef = CardDef { spell: spell(&[targets::CREATURE], appeal), ..oracle::APPEAL };

/// "Tap up to two target creatures your opponents control. Creatures you control gain vigilance until end of turn." With no
/// target chosen the second sentence is still done (the ruling); with every chosen target illegal nothing is (CR 608.2b).
fn authority(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Vigilance]).0 }>(g, item)
}

pub static AUTHORITY: CardDef =
    CardDef { spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, 2)], authority), ..oracle::AUTHORITY };

pub static CARD: CardDef = CardDef { split: Some((&APPEAL, &AUTHORITY)), ..oracle::APPEAL_AUTHORITY };

pub static EXTRA: &[&CardDef] = &[&APPEAL, &AUTHORITY];
