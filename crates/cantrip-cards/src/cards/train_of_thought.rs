use cantrip_api::*;
use cantrip_mechanics::{effects, replicate};
use cantrip_oracle as oracle;

/// "Draw a card." (CR 121.1), replicated for {1}{U} each time it is paid (CR 702.56a, 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 1)),
    kicker: multikicker(mana("{1}{U}")),
    abilities: &[replicate::trigger("Replicate {1}{U} (When you cast this spell, copy it for each time you paid its replicate cost.)")],
    ..oracle::TRAIN_OF_THOUGHT
};
