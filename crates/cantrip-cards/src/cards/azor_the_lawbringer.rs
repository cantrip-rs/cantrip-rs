use cantrip_api::*;
use cantrip_mechanics::library::instant_or_sorcery_card;
use cantrip_mechanics::triggers::{THIS_ATTACKS, THIS_ENTERS};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new("PayToGainLifeAndDraw", "pay {X}{W}{U}{U}?", "If you do, you gain X life and draw X cards", "Pay {cost}", "Don't pay").no_default();

/// "Each opponent can't cast instant or sorcery spells during that player's next turn": one rule for each opponent, about that
/// player's own next turn (CR 611.2a). One made during an opponent's turn is about the turn they take after it, so the rule
/// carries the number of the turn it was made in.
fn silence_each_opponents_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let made = g.state().turn.number;
    instruction(g, |g| {
        for player in opponents {
            g.add_lasting_rule_with_value(item, 0, Target::Player(player), made, Duration::EndOfNextTurnOf(player));
        }
    });
    Ok(())
}

/// During a turn of the player named that began after the rule was made; the engine binds that player alone (`LastingRuleKind::CantBeCast`).
fn instants_and_sorceries_in_their_next_turn(q: &dyn Query, _: &Asker, about: Target, spell: ObjectId) -> bool {
    let turn = &q.state().turn;
    about == Target::Player(turn.active) && turn.number != q.replacement_value() && instant_or_sorcery_card(q, spell)
}

/// X is chosen as the cost is paid (CR 107.3f), 0 included.
fn pay_to_gain_life_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(x) = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}{W}{U}{U}"), PayX::ANY, &PAY_X)? else { return Ok(()) };
    g.gain_life(you, x as i32);
    g.draw(you, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            silence_each_opponents_next_turn,
            "When Azor enters, each opponent can't cast instant or sorcery spells during that player's next turn.",
        ),
        triggered(THIS_ATTACKS, pay_to_gain_life_and_draw, "Whenever Azor attacks, you may pay {X}{W}{U}{U}. If you do, you gain X life and draw X cards."),
    ],
    lasting_rules: &[LastingRule {
        text: "That player can't cast instant or sorcery spells during their next turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: instants_and_sorceries_in_their_next_turn,
    }],
    ..oracle::AZOR_THE_LAWBRINGER
};
