use cantrip_api::*;
use cantrip_mechanics::{haste_until_end_of_turn, pump, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gets +2/+0 and gains haste until end of turn." (CR
/// 613.1b, 611.2a, 702.10): three sentences, the +2/+0 and the haste one instruction together (CR 608.2c). A target no longer
/// legal, and nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    g.untap(creature);
    g.end_sentence();
    instruction(g, |g| {
        pump(g, item.object, creature, 2, 0);
        haste_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    madness: Some(mana("{3}{R}")),
    ..oracle::MALEVOLENT_WHISPERS
};
