use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{disturb, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets -2/-0." (CR 613.4c): a layer 7c change to power only; toughness is left alone.
pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<-2, 0>, "Enchanted creature gets -2/-0.")],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::SPECTRAL_BINDING
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::target_creature_gets::<-2, 0>,
        "Whenever this creature attacks, target creature an opponent controls gets -2/-0 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ways: &[disturb::way(cost("{1}{U}"), "Disturb {1}{U}")],
    back: Some(&BACK),
    ..oracle::BINDING_GEIST
};
