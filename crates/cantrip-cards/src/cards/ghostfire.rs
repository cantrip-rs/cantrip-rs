use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Ghostfire is colorless." A characteristic-defining ability (CR 604.3), so it holds in every zone, the spell on the stack
/// included (CR 105.2c). The colour override is the one devoid uses (CR 702.114a): the mana cost still has {R}, only the colour is
/// changed. "Ghostfire deals 3 damage to any target." (CR 120.3, 608.2b).
pub static CARD: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    ..oracle::GHOSTFIRE
};
