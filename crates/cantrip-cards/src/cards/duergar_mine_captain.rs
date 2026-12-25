use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R/W}, {Q}"),
        effects::attacking_creatures_get_until_end_of_turn::<1, 0>,
        "{1}{R/W}, {Q}: Attacking creatures get +1/+0 until end of turn.",
    )],
    ..oracle::DUERGAR_MINE_CAPTAIN
};
