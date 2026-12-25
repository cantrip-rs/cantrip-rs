use cantrip_api::*;
use cantrip_mechanics::{choose, replacements, statics::skip_your_draw_step, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, you may pay any amount of life. If you do, draw that many cards." (CR 603.2, 119.4).
/// The number is chosen as the ability resolves, from zero up to the life the controller can pay (CR 119.4, 119.8: none while
/// they can't lose life); zero is not paying. The life is then paid and that many cards drawn.
fn pay_any_life_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let most = g.payable_resolution_life(player);
    let paying = choose::number(g, player, item.object, 0, most, "Pay life")?;
    if paying == 0 {
        return Ok(());
    }
    g.pay_life(player, paying);
    g.draw(player, paying);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        pay_any_life_then_draw,
        "At the beginning of your end step, you may pay any amount of life. If you do, draw that many cards.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        replacements::card_or_token_to_your_graveyard,
        replacements::exile_instead_apply,
        "If a card or token would be put into your graveyard from anywhere, exile it instead.",
    )],
    play_rules: &[PlayRule::MaximumHandSize(Some(5))],
    skip_steps: &[SkipStep { applies: skip_your_draw_step, step: Step::Draw }],
    ..oracle::NECRODOMINANCE
};
