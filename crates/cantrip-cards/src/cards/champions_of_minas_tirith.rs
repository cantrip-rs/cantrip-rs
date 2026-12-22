use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, combat, effects, monarch, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost}?", "If you don't, you can't attack that player this combat", "Pay {cost}", "Don't pay");

/// "At the beginning of combat on each opponent's turn" (CR 507.1, 603.2), about that opponent.
fn beginning_of_combat_on_an_opponents_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::each_players_beginning_of_combat(q, me.source, event)
        .filter(|fired| q.state().opponents(me.controller).any(|o| fired.subject == Target::Player(o)))
}

/// "That opponent may pay {X}, where X is the number of cards in their hand. If they don't, they can't attack you this combat."
/// (CR 118.12, 508.1c): X is counted as this resolves, and with an empty hand {0} is still a cost they may decline. The ban is on
/// attacking the player, not a planeswalker they control (the card's ruling).
fn they_pay_for_each_card_in_hand_or_cant_attack_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(they) = item.subject else { return Ok(()) };
    let x = cards_in_hand(g, they) as u32;
    if !g.may_pay(g.item_asker(item, they), item.object, Cost::mana(ManaCost::defined_x(x)), &PAY)? {
        g.add_lasting_rule(item, 0, Target::Player(item.controller), Duration::EndOfCombat);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            when_asked(EventMask::STEP_BEGAN, beginning_of_combat_on_an_opponents_turn),
            they_pay_for_each_card_in_hand_or_cant_attack_you,
            "At the beginning of combat on each opponent's turn, if you're the monarch, that opponent may pay {X}, where X is the number of cards in their hand. If they don't, they can't attack you this combat.",
        )
        .condition(monarch::you_are_the_monarch),
    ],
    lasting_rules: &[LastingRule {
        text: "they can't attack you this combat.",
        rule: LastingRuleKind::CantAttackYou,
        applies: combat::creature_of_the_active_player,
    }],
    ..oracle::CHAMPIONS_OF_MINAS_TIRITH
};
