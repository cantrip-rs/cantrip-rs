use cantrip_api::*;
use cantrip_mechanics::{bushido, damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Target attacking or blocking Spirit" (CR 115.1, 508.1k, 509.1g): both conditions, Spirit read through this card's words
/// (CR 612.2).
fn attacking_or_blocking_spirit(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_or_blocking_creature_filter(q, asker, t) && targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Spirit])
}

/// "This creature deals 1 damage to target attacking or blocking Spirit" (CR 120.3).
fn deal_one_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        ability(TAP, deal_one_damage, "{T}: This creature deals 1 damage to target attacking or blocking Spirit.")
            .targets(&[target(attacking_or_blocking_spirit)]),
    ],
    ..oracle::TAKENOS_CAVALRY
};
