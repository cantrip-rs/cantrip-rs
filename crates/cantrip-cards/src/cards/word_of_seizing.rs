use cantrip_api::*;
use cantrip_mechanics::{haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "Untap target permanent and gain control of it until end of turn. It gains haste until end of turn." (CR 613.1b, 611.2a,
/// 702.10): any permanent; the haste matters only to a creature (CR 302.6). Nothing if the target is no longer legal (CR 608.2b).
/// It is untapped first, still under its old controller's control (CR 608.2c), whose "becomes untapped" abilities trigger. Split
/// second (CR 702.61a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(it) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.untap(it);
        g.gain_control(item.object, it, item.controller, Duration::EndOfTurn);
    });
    g.end_sentence();
    haste_until_end_of_turn(g, item.object, it);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::PERMANENT], effect),
    ..oracle::WORD_OF_SEIZING
};
