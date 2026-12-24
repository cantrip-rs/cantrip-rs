use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, triggers::you_or_your_permanent_targeted_by_an_opponent),
        triggers::counter_that_spell_or_ability_unless_its_controller_pays::<1>,
        "Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}.",
    )],
    ..oracle::UNSETTLED_MARINER
};
