use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const GAIN: Question = Question::new(
    "GainControl",
    "gain control of that artifact?",
    "If you do, this creature assigns no combat damage this turn",
    "Gain control",
    "Don't gain control",
);

/// "You may gain control of target artifact defending player controls. If you do, this creature assigns no combat damage this turn." (CR
/// 510.1, 608.2c-d, 611.2a): the control has no end.
fn plunder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN))?
        && g.gain_control(item.object, artifact, item.controller, Duration::Indefinite)
    {
        g.end_sentence();
        g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        plunder,
        "Whenever this creature attacks and isn't blocked, you may gain control of target artifact defending player controls. If you do, this creature assigns no combat damage this turn.",
    )
    .targets(&[targets::ARTIFACT_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::KUKEMSSA_PIRATES
};
