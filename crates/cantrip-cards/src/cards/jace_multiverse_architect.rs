use cantrip_api::*;
use cantrip_mechanics::{combat, effects, library, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} so creatures you control can attack Jaces their controller controls?", "", "Pay {cost}", "Don't pay");

/// "At the beginning of combat on each opponent's turn, they may pay {2}. If they don't, creatures they control can't attack Jaces you
/// control this turn" (CR 118.12, 508.1c, 611.2c): a rule about whatever creatures that player controls and whatever Jaces you control
/// as attackers are declared, one that entered since included. It is no restriction on attacking you or your other permanents, and it
/// stays though this Jace has left (CR 611.2a). "They" are the player whose turn it is, the rule lasting for that turn alone.
fn pay_or_leave_jaces_alone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(they) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, they), item.object, cost("{2}"), &PAY)? {
        g.add_lasting_rule(item, 0, Target::Player(item.controller), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_OPPONENTS_BEGINNING_OF_COMBAT,
            pay_or_leave_jaces_alone,
            "At the beginning of combat on each opponent's turn, they may pay {2}. If they don't, creatures they control can't attack Jaces you control this turn.",
        ),
        ability(loyalty(1), effects::draw_two_then_put_on_the_bottom::<1>, "+1: Draw two cards, then put a card from your hand on the bottom of your library."),
        ability(
            loyalty(-3),
            library::exile_first_target_then_reveal_until_a_creature_or_planeswalker,
            "\u{2212}3: Exile another target planeswalker or creature you control. Reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.",
        )
        .targets(&[targets::ANOTHER_CREATURE_OR_PLANESWALKER_YOU_CONTROL]),
    ],
    lasting_rules: &[LastingRule {
        text: "creatures they control can't attack Jaces you control this turn.",
        rule: LastingRuleKind::CantAttackYourPermanentsOfType(Subtype::Jace),
        applies: combat::creature_of_the_active_player,
    }],
    ..oracle::JACE_MULTIVERSE_ARCHITECT
};
