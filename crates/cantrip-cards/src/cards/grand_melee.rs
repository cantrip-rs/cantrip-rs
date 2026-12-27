use cantrip_api::*;
use cantrip_mechanics::combat::all_creatures_block_if_able;
use cantrip_oracle as oracle;

/// "All creatures attack each combat if able." (CR 508.1d): a rule of this enchantment's about every creature and no ability the
/// creatures have (CR 613.11), so one that has lost all its abilities must attack too.
fn all_creatures_attack_if_able(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    attack_requirements: &[all_creatures_attack_if_able],
    blocks_each_combat: &[all_creatures_block_if_able],
    ..oracle::GRAND_MELEE
};
