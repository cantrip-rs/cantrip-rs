use cantrip_api::*;
use cantrip_mechanics::attach;
use cantrip_oracle as oracle;

/// "All creatures able to block equipped creature do so" (CR 509.1c): the requirement an Aura's "enchanted creature" makes,
/// on the creature this is attached to.
pub static CARD: CardDef = CardDef {
    block_requirements: &[attach::creatures_able_to_block_enchanted_creature_do_so],
    abilities: &[attach::equip(mana("{3}"), "Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)")],
    ..oracle::NEMESIS_MASK
};
