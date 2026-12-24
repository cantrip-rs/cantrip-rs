use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers};
use cantrip_oracle as oracle;

const MAY_DRAW: Question = Question::new("Draw", "draw a card?", "If you do, you can't attack that player or permanents they control during your next turn", "Draw", "Don't draw");

/// "You draw a card and that player may draw a card. If they do, that player can't attack you or permanents you control during their
/// next turn." (CR 121.1, 121.3, 118.12, 508.1c, 611.2a): the damaged player is the trigger's subject. "If they do" is whether they
/// chose to draw; one who can't draw is not asked (`effects::may_draw`). The rule is a resolved one that outlives Willie, protects the
/// ability's controller and waits for that player's next turn (`LastingRuleKind::CantAttackYouOrPermanentsYouControl`).
fn draw_and_that_player_may_draw_for_peace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(that_player) = item.subject.player() else { return Ok(()) };
    effects::draw(g, item, 1)?;
    if effects::may_draw(g, that_player, item.object, 1, &MAY_DRAW)? {
        g.end_sentence();
        g.add_lasting_rule(item, 0, Target::Player(item.controller), Duration::EndOfNextTurnOf(that_player));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
        draw_and_that_player_may_draw_for_peace,
        "Whenever Willie Lumpkin deals combat damage to an opponent, you draw a card and that player may draw a card. If they do, that player can't attack you or permanents you control during their next turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "that player can't attack you or permanents you control during their next turn.",
        rule: LastingRuleKind::CantAttackYouOrPermanentsYouControl,
        applies: combat::creature_of_the_active_player,
    }],
    ..oracle::WILLIE_LUMPKIN_POSTMAN
};
