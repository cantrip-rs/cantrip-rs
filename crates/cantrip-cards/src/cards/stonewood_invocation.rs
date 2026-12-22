use cantrip_api::*;
use cantrip_mechanics::{effects::gain_until_end_of_turn, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +5/+5 and gains shroud until end of turn" (CR 611.2a, 702.18a): one instruction; nothing if it is no
/// longer a legal target (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        instruction(g, |g| {
            pump(g, item.object, creature, 5, 5);
            gain_until_end_of_turn(g, item.object, creature, Keyword::Shroud);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): while it is on the stack, players can't cast spells or activate abilities that aren't mana
    // abilities; the core enforces it.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::STONEWOOD_INVOCATION
};
