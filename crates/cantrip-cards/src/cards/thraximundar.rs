use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "Whenever Thraximundar attacks, defending player sacrifices a creature of their choice." (CR 508.1m, 701.21a.) The defending
/// player is the one Thraximundar attacked, or the controller of the planeswalker or protector of the battle it attacked
/// (`Query::defending_player`), as it was when the attack was declared (CR 506.4). A defending player with no creature sacrifices
/// nothing.
fn defending_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(defending) = g.defending_player(item.object) {
        sacrifice_chosen(g, defending, item.object, 1, |chars| chars.is(CardType::Creature))?;
    }
    Ok(())
}

/// "Whenever a player sacrifices a creature, you may put a +1/+1 counter on Thraximundar." (CR 603.2, 122.1, 701.21a.) Every
/// player's sacrifice counts; the controller of Thraximundar is asked (CR 603.5) and nothing is asked once it has left.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            defending_player_sacrifices_a_creature,
            "Whenever Thraximundar attacks, defending player sacrifices a creature of their choice.",
        ),
        triggered(
            triggers::A_PLAYER_SACRIFICES_A_CREATURE,
            effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "Whenever a player sacrifices a creature, you may put a +1/+1 counter on Thraximundar.",
        ),
    ],
    ..oracle::THRAXIMUNDAR
};
