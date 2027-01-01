use cantrip_api::*;
use cantrip_mechanics::combat::choose_attack_target;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

static RETURN: Question = Question::new(
    "ReturnToBattlefield",
    "pay {cost} to return {subject} from your graveyard to the battlefield tapped and attacking?",
    "It returns with a +1/+1 counter on it",
    "Pay {cost}",
    "Leave it",
);

/// "You may pay {R}{R}. If you do, return this card from your graveyard to the battlefield tapped and attacking with a +1/+1
/// counter on it." (CR 118.12, 508.4, 122.6): paid as it resolves, only while the card is the one that triggered (CR 400.7). It
/// attacks what its controller chooses (the ruling, 2022-09-09) and was never declared an attacker; with nothing to attack it is
/// only tapped.
fn pay_to_return_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if is_live(g, item.object) && g.may_pay(g.item_asker(item, you), item.object, cost("{R}{R}"), &RETURN)? {
        let defender = choose_attack_target(g, you, item.object)?.unwrap_or(Target::None);
        g.put_onto_battlefield_attacking(item.object, you, defender, &[(CounterKind::PlusOne, 1)])?;
    }
    Ok(())
}

/// "Flying, haste" are core keywords; "This creature can't block" (CR 604.1) is kept beside them.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste, Keyword::CantBlock]),
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<3>),
        pay_to_return_attacking,
        "Whenever you attack with three or more creatures, you may pay {R}{R}. If you do, return this card from your graveyard to the battlefield tapped and attacking with a +1/+1 counter on it.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::PHOENIX_CHICK
};
