use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cast_rules: &[statics::opponents_cant_cast_spells_during_your_turn],
    activation_rules: &[statics::opponents_cant_activate_permanent_abilities_during_your_turn],
    ..oracle::GRAND_ABOLISHER
};

pub static EXTRA: &[&CardDef] = &[];
