use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS_ALONE;
use cantrip_oracle as oracle;

/// "It can't be blocked this combat" (CR 509.1b, 611.2a): an effect on Ma Chao that ends with this combat phase, so a second combat of
/// the turn is judged anew.
fn cant_be_blocked_this_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::CantBeBlocked, Duration::EndOfCombat);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_ALONE, cant_be_blocked_this_combat, "Whenever Ma Chao attacks alone, it can't be blocked this combat.")],
    ..oracle::MA_CHAO_WESTERN_WARRIOR
};
