use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
        Layer::PtDefine,
        statics::power_is_instant_and_sorcery_cards_in_your_graveyard,
        "Spellheart Chimera's power is equal to the number of instant and sorcery cards in your graveyard.",
    )
    .lost_pt(0, 3),
    ],
    ..oracle::SPELLHEART_CHIMERA
};
