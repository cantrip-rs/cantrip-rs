use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice an artifact or creature." (CR 118.8, 601.2h) "Draw two cards."
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 2)),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact_or_creature)),
    ..oracle::COSTLY_PLUNDER
};
