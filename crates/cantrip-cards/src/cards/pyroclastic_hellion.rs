use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may return a land you control to its owner's hand. When you do, this creature deals 2 damage to each opponent" (CR 608.2d,
/// 603.12): the land is chosen as the ability resolves, or none; the reflexive ability triggers only if it was put into a hand, which
/// one a replacement sent elsewhere, a commander to the command zone (CR 903.9b), never was (CR 603.2g, 614.6) - "when you do" asks what
/// happened, where "if you do" asks what you chose (CR 118.12). Players may respond to it before the damage.
fn may_return_a_land_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = g.permanents_of(item.controller);
    let rule = select::Selection::of(select::up_to(1), &[select::LAND]).called("land");
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, permanents, rule)?;
    if !g.return_to_hand(&chosen).is_empty() {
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
