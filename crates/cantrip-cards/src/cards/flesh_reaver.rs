use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to a creature or opponent" (CR 603.2, 120.3): in combat or not, each creature and each
/// opponent dealt damage a trigger of its own; a planeswalker that is no creature, a battle and its own controller are neither.
fn deals_damage_to_a_creature_or_opponent(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_deals_damage_to_a_creature(q, asker, event).or_else(|| triggers::this_deals_damage_to_opponent(q, asker, event))
}

/// "This creature deals that much damage to you" (CR 120.3): all the damage it dealt, more than the creature's toughness included.
fn that_much_damage_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, Target::Player(item.controller), item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, deals_damage_to_a_creature_or_opponent),
        that_much_damage_to_you,
        "Whenever this creature deals damage to a creature or opponent, this creature deals that much damage to you.",
    )
    .damage_amount()],
    ..oracle::FLESH_REAVER
};
