use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may return a land you control to its owner's hand. When you do, this creature deals 2 damage to each opponent" (CR 608.2d,
/// 603.12): the land is chosen as the ability resolves, or none; only if one is chosen does the reflexive ability trigger, and players
/// may respond to it before the damage.
fn may_return_a_land_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_return_one_you_control_to_hand(g, item, |q, id| q.chars(id).is(CardType::Land))? {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_return_a_land_when_you_do,
        "When this creature enters, you may return a land you control to its owner's hand. When you do, this creature deals 2 damage to each opponent.",
    )],
    delayed: &[delayed_trigger(effects::damage_each_opponent_n::<2>, "When you do, this creature deals 2 damage to each opponent.")],
    ..oracle::PYROCLASTIC_HELLION
};
