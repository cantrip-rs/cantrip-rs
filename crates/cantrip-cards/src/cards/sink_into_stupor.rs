use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    ..oracle::SOPORIFIC_SPRINGS
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_NONLAND_PERMANENT_AN_OPPONENT_CONTROLS], effects::return_first_target_spell_or_permanent_to_hand),
    back: Some(&BACK),
    ..oracle::SINK_INTO_STUPOR
};
