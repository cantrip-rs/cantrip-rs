use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Retrace]),
    spell: spell(&[], effects::untap_attackers_then_add_combat_and_main_phases),
    ..oracle::WAVES_OF_AGGRESSION
};
