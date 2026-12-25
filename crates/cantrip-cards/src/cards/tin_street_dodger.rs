use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        combat::this_gets_its_block_rule_this_turn,
        "{R}: This creature can't be blocked this turn except by creatures with defender.",
    )],
    lasting_block_rules: &[combat::EXCEPT_BY_DEFENDER],
    ..oracle::TIN_STREET_DODGER
};
