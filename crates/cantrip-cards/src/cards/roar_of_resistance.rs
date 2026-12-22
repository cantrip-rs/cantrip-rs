use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, your_creature_tokens};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to give creatures attacking your opponents +2/+0?", "", "Pay {cost}", "Don't pay");

/// Whether `attacker` is "attacking your opponents and/or planeswalkers they control": not one attacking you, a planeswalker of
/// yours, or a battle (CR 508.5), and not one whose planeswalker has left combat (CR 506.4c).
fn attacks_your_opponents(g: &dyn Game, you: PlayerId, attacker: &Attacker) -> bool {
    match attacker.target {
        Target::Player(player) => player != you,
        Target::Object(id) => g.controller(id) != you && g.chars(id).is(CardType::Planeswalker),
        _ => false,
    }
}

/// "You may pay {1}{R}. If you do, creatures attacking your opponents and/or planeswalkers they control get +2/+0 until end of
/// turn": one payment for all of them, whoever controls them, as they are when it is paid (CR 611.2c).
fn pay_to_pump_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.may_pay(g.item_asker(item, you), item.object, cost("{1}{R}"), &PAY)? {
        effects::pump_creatures_where(
            g,
            item.object,
            |g, id| g.state().attackers.iter().any(|a| a.id == id && attacks_your_opponents(g, you, a)),
            2,
            0,
        );
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creature_tokens, have_haste, "Creature tokens you control have haste.")],
    abilities: &[triggered(
        when(EventMask::ATTACKERS_DECLARED, triggers::one_or_more_creatures_attack),
        pay_to_pump_attackers,
        "Whenever one or more creatures attack, you may pay {1}{R}. If you do, creatures attacking your opponents and/or planeswalkers they control get +2/+0 until end of turn.",
    )],
    ..oracle::ROAR_OF_RESISTANCE
};
