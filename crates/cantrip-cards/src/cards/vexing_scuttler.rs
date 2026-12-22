use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{6}{U}"), targets::filters::creature, "Emerge {6}{U}")],
    abilities: &[triggered(
        CAST_THIS_SPELL,
        effects::may_return_first_target_to_hand,
        "When you cast this spell, you may return target instant or sorcery card from your graveyard to your hand.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::VEXING_SCUTTLER
};
