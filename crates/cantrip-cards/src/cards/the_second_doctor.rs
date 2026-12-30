use cantrip_api::*;
use cantrip_mechanics::{combat, effects, players, triggers};
use cantrip_oracle as oracle;

const DRAW: Question = Question::new(
    "Draw",
    "draw a card?",
    "An opponent of The Second Doctor's controller who does can't attack that player or permanents they control during their next turn",
    "Draw",
    "Don't draw",
);

/// "Each player may draw a card. Each opponent who does can't attack you or permanents you control during their next turn." (CR 101.4,
/// 611.2): each says in turn order, then those who said yes draw, and each opponent among them is under a ban for
/// their next turn, one that protects you.
fn how_civil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut drawing = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        if effects::ask_may_draw(g, player, item.object, 1, &DRAW)? {
            drawing.push(player);
        }
        Ok(())
    })?;
    for &player in &drawing {
        g.draw(player, 1);
    }
    g.end_sentence();
    for &player in drawing.iter().filter(|&&player| player != you) {
        g.add_lasting_rule(item, 0, Target::Player(you), Duration::DuringNextTurnOf(player));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::MaximumHandSizeOf(|_, _, _| true, |_, _| None)],
    lasting_rules: &[LastingRule {
        text: "Can't attack The Second Doctor's controller or permanents they control during their next turn.",
        rule: LastingRuleKind::CantAttackYouOrPermanentsYouControl,
        applies: combat::creature_of_the_active_player,
    }],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        how_civil,
        "How Civil of You \u{2014} At the beginning of your end step, each player may draw a card. Each opponent who does can't attack you or permanents you control during their next turn.",
    )],
    ..oracle::THE_SECOND_DOCTOR
};
