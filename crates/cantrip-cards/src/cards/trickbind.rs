use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, targets};
use cantrip_oracle as oracle;

/// "Counter target activated or triggered ability" (CR 701.6, 115.1). Counters the ability as it is on the stack, if it is still a
/// legal target (CR 608.2b); a mana ability is never on the stack to be targeted (CR 605.3b). "If a permanent's ability is countered
/// this way, activated abilities of that permanent can't be activated this turn" (CR 611.2a, 602.5): the source permanent of the
/// countered ability, if it is still on the battlefield (CR 400.7), gets the restriction until the end of the turn, mana abilities
/// included; its triggered and static abilities are unaffected. An ability that can't be countered is still on the stack, and
/// nothing was countered this way (CR 101.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(countered) = counter_target_ability(g, item, 0) else { return Ok(()) };
    let left_the_stack = !g.state().stack.iter().any(|i| i.serial == countered.serial);
    if left_the_stack && targets::permanent(g, countered.object) {
        g.add_effect(item.object, countered.object, EffectKind::CantActivateAbilities, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): while it is on the stack, players can't cast spells or activate abilities that aren't mana
    // abilities; the core enforces it.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::ACTIVATED_OR_TRIGGERED_ABILITY], effect),
    ..oracle::TRICKBIND
};
