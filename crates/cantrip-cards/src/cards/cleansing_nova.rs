use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_all_creatures, "Destroy all creatures."),
    mode(
        effects::destroy_all_of_two_types::<{ CardType::Artifact as u8 }, { CardType::Enchantment as u8 }>,
        "Destroy all artifacts and enchantments.",
    ),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CLEANSING_NOVA };
