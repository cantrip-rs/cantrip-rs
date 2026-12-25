use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}"), cantrip_mechanics::effects::return_first_target_to_hand, "{1}{W}: Return target artifact card with mana value 1 or less from your graveyard to your hand.")
        .targets(&[targets::ARTIFACT_CARD_WITH_MANA_VALUE_1_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::AURIOK_SALVAGERS
};
