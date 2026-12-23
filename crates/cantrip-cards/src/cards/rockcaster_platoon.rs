use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature deals 2 damage to each creature with flying and each player" (CR 120.3), all dealt together.
fn deal_two_to_each_creature_with_flying_and_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_with_flying_and_each_player(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{G}"),
        deal_two_to_each_creature_with_flying_and_each_player,
        "{4}{G}: This creature deals 2 damage to each creature with flying and each player.",
    )],
    ..oracle::ROCKCASTER_PLATOON
};
