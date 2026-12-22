use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt this turn" (CR 615.1, 611.2a): a prevention effect until end of turn, of
/// combat damage dealt to anyone by anything. It is about no object, so it lasts though the Kami was sacrificed to make it.
fn prevent_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_this_turn(g, item, 0);
    Ok(())
}

/// "Sacrifice this creature: ..." - no {T} in the cost, so the Kami can pay it tapped or the turn it came under its
/// controller's control (CR 302.6), at any time its controller has priority (CR 117.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, prevent_combat_damage, "Sacrifice this creature: Prevent all combat damage that would be dealt this turn.")],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::KAMI_OF_FALSE_HOPE
};
