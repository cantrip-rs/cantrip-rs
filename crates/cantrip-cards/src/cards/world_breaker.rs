use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            triggers::CAST_THIS_SPELL,
            effects::exile_first_target,
            "When you cast this spell, exile target artifact, enchantment, or land.",
        )
        .targets(&[targets::ARTIFACT_ENCHANTMENT_OR_LAND]),
        ability(
            cost("{2}{C}").and(sacrifice(1, targets::filters::land)),
            effects::return_this_to_hand,
            "{2}{C}, Sacrifice a land: Return this card from your graveyard to your hand.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::WORLD_BREAKER
};
