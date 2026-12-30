use cantrip_api::*;
use cantrip_mechanics::{behold, hand, soulshift, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(sacrifice(1, behold::spirit)),
            hand::first_target_discards_a_card_you_choose,
            "{1}, Sacrifice a Spirit: Target opponent reveals their hand. You choose a card from it. That player discards that card. Activate only as a sorcery.",
        )
        .targets(&[targets::OPPONENT])
        .sorcery_speed(),
        soulshift::trigger::<4>("Soulshift 4"),
    ],
    ..oracle::HE_WHO_HUNGERS
};
