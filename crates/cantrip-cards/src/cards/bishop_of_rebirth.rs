use cantrip_api::*;
use cantrip_mechanics::effects::may_return_first_target_to_battlefield;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        may_return_first_target_to_battlefield,
        "Whenever this creature attacks, you may return target creature card with mana value 3 or less from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::BISHOP_OF_REBIRTH
};
