use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{W}"), effects::creatures_you_control_get::<1, 1>, "{2}{W}: Creatures you control get +1/+1 until end of turn.")],
    ..oracle::GERRARDS_BATTLE_CRY
};
