use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "If you control a green or white permanent": the ability's controller controls a permanent of one of the two colours. The colours
/// are words of this enchantment's text (CR 612.2). Checked when the upkeep trigger triggers and again as it resolves (CR 603.4).
fn controls_green_or_white(q: &dyn Query, asker: &Asker) -> bool {
    let words = q.words(asker.source);
    let (green, white) = (words.color(Color::Green), words.color(Color::White));
    q.permanents_of(asker.controller).into_iter().map(|id| q.chars(id).colors).any(|colors| colors.has(green) || colors.has(white))
}

/// "If you control a green permanent and a white permanent": one permanent of each colour (one of them may be both), as it resolves.
fn controls_green_and_white(g: &dyn Game, item: &StackItem) -> bool {
    let words = g.words(item.object);
    let controls = |color| g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).colors.has(words.color(color)));
    controls(Color::Green) && controls(Color::White)
}

/// "Target player loses 1 life. If you control a green permanent and a white permanent, that player loses 3 life instead." The
/// trigger's condition is rechecked here as it resolves, and the amount is set by the colours then controlled (CR 608.2h).
fn target_player_loses_1_or_3_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0)
        && let Target::Player(player) = item.target(0)
    {
        let life = if controls_green_and_white(g, item) { 3 } else { 1 };
        g.lose_life(player, life);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        target_player_loses_1_or_3_life,
        "At the beginning of your upkeep, if you control a green or white permanent, target player loses 1 life. If you control a green permanent and a white permanent, that player loses 3 life instead.",
    )
    .condition(controls_green_or_white)
    .targets(&[targets::PLAYER])],
    ..oracle::NECRA_SANCTUARY
};
