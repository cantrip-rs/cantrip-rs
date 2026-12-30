use cantrip_api::*;
use cantrip_mechanics::triggers::YOU_DRAW_YOUR_SECOND_CARD;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, this creature deals 3 damage to any target." (CR 121.2, 603.2, 120.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_DRAW_YOUR_SECOND_CARD,
        effects::damage_first_target::<3>,
        "Whenever you draw your second card each turn, this creature deals 3 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::IRENCRAG_PYROMANCER
};
