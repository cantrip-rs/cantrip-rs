use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY,
            effects::sacrifice_self,
            "When this creature becomes the target of a spell or ability, sacrifice it.",
        ),
        triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this creature dies, draw a card."),
    ],
    ..oracle::PHANTASMAL_SHIELDBACK
};
