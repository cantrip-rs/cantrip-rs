use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +1/+1 and gain lifelink until end of turn." (CR 115.1, 608.2b, 611.2a): zero to two
/// targets, each target judged as the spell resolves; a target no longer legal is simply not affected.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 1, 1, Keyword::Lifelink)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effect),
    ..oracle::CUTTHROAT_MANEUVER
};
