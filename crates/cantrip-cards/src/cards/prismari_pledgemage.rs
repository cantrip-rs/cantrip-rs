use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, effects::this_can_attack_as_though_it_didnt_have_defender, "Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature can attack this turn as though it didn't have defender.")],
    ..oracle::PRISMARI_PLEDGEMAGE
};
