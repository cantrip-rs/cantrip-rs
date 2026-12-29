use cantrip_api::*;
use cantrip_mechanics::{effects, haste_until_end_of_turn, targets, triggers};
use cantrip_oracle as oracle;

const GAIN: Question = Question::new(
    "GainControl",
    "gain control of that permanent until end of turn?",
    "If you do, untap it and it gains haste until end of turn",
    "Gain control",
    "Don't gain control",
);

/// "You may gain control of target permanent until end of turn. If you do, untap it and it gains haste until end of turn." (CR 608.2c-d,
/// 611.2a, 702.10): asked of a permanent you already control too, and it untaps and gains haste all the same.
fn dominate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN))?
        && g.gain_control(item.object, permanent, item.controller, Duration::EndOfTurn)
    {
        g.end_sentence();
        instruction(g, |g| {
            g.untap(permanent);
            haste_until_end_of_turn(g, item.object, permanent);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        dominate,
        "At the beginning of your upkeep, you may gain control of target permanent until end of turn. If you do, untap it and it gains haste until end of turn.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::DOMINUS_OF_FEALTY
};
