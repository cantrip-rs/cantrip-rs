use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost}?", "If you don't, sacrifice a permanent of your choice", "Pay {cost}", "Don't pay").no_default();

/// "Whenever an opponent casts a spell, that player sacrifices a permanent of their choice unless they pay {1}" (CR 603.2,
/// 118.12a, 701.21a): the caster, the subject, decides whether to pay {1} as the ability resolves; if they don't, they choose a
/// permanent they control to sacrifice. They are not asked when they control one permanent, and with no mana to pay they sacrifice.
fn that_player_sacrifices_a_permanent_unless_they_pay(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let asker = g.item_asker(item, player);
    if g.may_pay(asker, item.object, cost("{1}"), &PAY)? {
        return Ok(());
    }
    sacrifice_chosen(g, player, item.object, 1, |_| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        that_player_sacrifices_a_permanent_unless_they_pay,
        "Whenever an opponent casts a spell, that player sacrifices a permanent of their choice unless they pay {1}.",
    )],
    ..oracle::SPELLTITHE_ENFORCER
};
