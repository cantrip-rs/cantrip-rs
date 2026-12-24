use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Can't play lands" (CR 101.2, 305.1): only the land play; an effect still puts a land onto the battlefield (CR 305.4, the
/// 2004-10-04 rulings).
fn any_land(_: &dyn Query, _: &Asker, _: Target, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, lasting_rules::about_target_player_this_turn, "Sacrifice this creature: Target player can't play lands this turn.")
        .targets(&[targets::PLAYER])],
    lasting_rules: &[LastingRule {
        text: "Target player can't play lands this turn.",
        rule: LastingRuleKind::CantBePlayedAsLand,
        applies: any_land,
    }],
    ..oracle::PARDIC_MINER
};
