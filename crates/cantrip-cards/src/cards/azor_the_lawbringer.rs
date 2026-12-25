use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_mechanics::triggers::{THIS_ATTACKS, THIS_ENTERS};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new("PayToGainLifeAndDraw", "pay {X}{W}{U}{U}?", "If you do, you gain X life and draw X cards", "Pay {cost}", "Don't pay").no_default();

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
            lasting_rules::about_each_opponents_next_turn,
            "When Azor enters, each opponent can't cast instant or sorcery spells during that player's next turn.",
        ),
        triggered(THIS_ATTACKS, pay_to_gain_life_and_draw, "Whenever Azor attacks, you may pay {X}{W}{U}{U}. If you do, you gain X life and draw X cards."),
    ],
    lasting_rules: &[LastingRule {
        text: "That player can't cast instant or sorcery spells during their next turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: lasting_rules::instants_and_sorceries_in_their_next_turn,
    }],
    ..oracle::AZOR_THE_LAWBRINGER
};
