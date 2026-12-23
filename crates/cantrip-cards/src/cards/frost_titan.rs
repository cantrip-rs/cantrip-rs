use cantrip_api::intrinsic::ward_matches;
use cantrip_api::*;
use cantrip_mechanics::{
    effects, targets,
    triggers::{self, THIS_ENTERS_OR_ATTACKS},
};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_TARGET, ward_matches),
            triggers::counter_that_spell_or_ability_unless_its_controller_pays::<2>,
            "Whenever this creature becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {2}.",
        ),
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            effects::tap_and_keep_tapped,
            "Whenever this creature enters or attacks, tap target permanent. It doesn't untap during its controller's next untap step.",
        )
        .targets(&[targets::PERMANENT]),
    ],
    ..oracle::FROST_TITAN
};
