use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "It deals that much damage to you" (CR 120.3): all the damage dealt to it at once, however much, by this creature
/// as it last existed if it died of it (CR 113.7a).
fn that_much_damage_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, Target::Player(item.controller), item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DEALT_DAMAGE,
        that_much_damage_to_you,
        "Whenever this creature is dealt damage, it deals that much damage to you.",
    )
    .damage_amount()],
    ..oracle::JACKAL_PUP
};
