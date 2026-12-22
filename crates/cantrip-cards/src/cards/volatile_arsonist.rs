use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it deals `N` damage to each of up to one target creature, up to one target player, and/or up
/// to one target planeswalker": 1 by day, 2 at night. Each of the three slots is optional, so any mix of them is chosen, or none.
/// Each target still legal as this resolves is dealt the damage, all together (CR 120.3, 608.2b).
fn damage_to_each_target<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, N);
    Ok(())
}

/// The nightbound face, Dire-Strain Anarchist. Menace and haste come from the JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, damage_to_each_target::<2>, "Whenever this creature attacks, it deals 2 damage to each of up to one target creature, up to one target player, and/or up to one target planeswalker.")
        .targets(&[targets::CREATURE.optional(), targets::PLAYER.optional(), targets::PLANESWALKER.optional()])],
    ..oracle::DIRE_STRAIN_ANARCHIST
};

/// The daybound face, Volatile Arsonist. Menace, haste, and daybound come from the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, damage_to_each_target::<1>, "Whenever this creature attacks, it deals 1 damage to each of up to one target creature, up to one target player, and/or up to one target planeswalker.")
        .targets(&[targets::CREATURE.optional(), targets::PLAYER.optional(), targets::PLANESWALKER.optional()])],
    back: Some(&BACK),
    ..oracle::VOLATILE_ARSONIST
};
