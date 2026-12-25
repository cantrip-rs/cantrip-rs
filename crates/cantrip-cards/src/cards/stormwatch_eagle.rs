use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a land: Return this creature to its owner's hand." (CR 602.2, 701.21): the sacrifice is the cost, and the
/// creature leaves the battlefield only as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(sacrifice(1, targets::filters::land), effects::return_this_to_hand, "Sacrifice a land: Return this creature to its owner's hand.")],
    ..oracle::STORMWATCH_EAGLE
};
