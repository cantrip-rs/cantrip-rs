use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature deals X damage to each creature and each player" (CR 107.3a, 120.3): all dealt together, the creature itself
/// among them.
fn deal_x_to_each_creature_and_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_player_n(g, item, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}"),
        deal_x_to_each_creature_and_each_player,
        "{X}: This creature deals X damage to each creature and each player. Spend only black mana on X.",
    )
    .x_mana(XMana::only(Mana::B))],
    ..oracle::CRYPT_RATS
};
