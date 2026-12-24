use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], combat::target_creature_attacks_this_turn_if_able),
    splice: Some(Splice::onto_arcane(cost("{R}"))),
    lasting_rules: &[combat::MUST_ATTACK_THIS_TURN],
    ..oracle::INTO_THE_FRAY
};
