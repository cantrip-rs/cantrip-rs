use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_with_a_counter_of_kind::<{ CounterKind::PlusOne as usize }>,
        statics::have_reach,
        "This creature has reach as long as it has a +1/+1 counter on it.",
    )],
    ..oracle::AINOK_ARTILLERIST
};
