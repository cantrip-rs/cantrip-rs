use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Destroy target land unless its controller has this creature deal 2 damage to them." (CR 602.2, 115.1, 701.8a): the same
/// choice as Lava Blister, made by the target land's controller as the ability resolves; the damage comes from this creature.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::destroy_first_target_unless_its_controller_takes_damage::<2>,
        "{T}: Destroy target land unless its controller has this creature deal 2 damage to them.",
    )
    .targets(&[targets::LAND])],
    ..oracle::DWARVEN_DRILLER
};
