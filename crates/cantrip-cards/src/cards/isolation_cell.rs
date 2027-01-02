use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY_TO_AVOID_LOSING_LIFE: Question = Question::new("LoseLife", "pay {cost} to avoid losing 2 life?", "", "Pay {cost}", "Don't pay");

/// "That player loses 2 life unless they pay {2}." (CR 118.12a, 608.2d, 119.3): the opponent who cast the creature spell, the
/// trigger's subject, chooses as the ability resolves whether to pay; declining, or unable to pay, they lose 2 life.
fn lose_2_life_unless_they_pay_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, player), item.object, Cost::mana(generic(2)), &PAY_TO_AVOID_LOSING_LIFE)? {
        g.lose_life(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        lose_2_life_unless_they_pay_2,
        "Whenever an opponent casts a creature spell, that player loses 2 life unless they pay {2}.",
    )],
    ..oracle::ISOLATION_CELL
};
