use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}").and(TAP).and(SACRIFICE_THIS),
        effects::destroy_all_of_type::<{ CardType::Enchantment as u8 }>,
        "{2}{W}, {T}, Sacrifice this creature: Destroy all enchantments.",
    )],
    ..oracle::NOVA_CLERIC
};
