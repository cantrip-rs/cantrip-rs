use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::gain_life(g, item, 10),
            "When this enchantment enters, you gain 10 life.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            effects::you_lose_life::<10>,
            "When this enchantment leaves the battlefield, you lose 10 life.",
        ),
    ],
    ..oracle::DELUSIONS_OF_MEDIOCRITY
};
