use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may return another target creature you control to its owner's hand. If you do, you gain life equal to that creature's mana
/// value" (CR 608.2b, 118.12, 202.3): asked only if the target is still legal; its mana value is read as it last was on the battlefield
/// (CR 608.2h), so a copy's is the one it copied and a token's is what the token has.
fn may_return_target_then_gain_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(creature) as i32;
    if effects::ask_may(g, item.controller, item.object, Purpose::ReturnToHand)? {
        g.return_to_hand(&[creature]);
        g.end_sentence();
        g.gain_life(item.controller, mana_value);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            may_return_target_then_gain_its_mana_value,
            "When Niambi enters, you may return another target creature you control to its owner's hand. If you do, you gain life equal to that creature's mana value.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        ability(
            cost("{1}{W}{U}, {T}").and(discard(1, targets::filters::legendary_card)),
            |g, item| effects::draw(g, item, 2),
            "{1}{W}{U}, {T}, Discard a legendary card: Draw two cards.",
        ),
    ],
    ..oracle::NIAMBI_ESTEEMED_SPEAKER
};
