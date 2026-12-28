use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target player can't play lands this turn. Draw a card." (CR 611.2a, 608.2c): the restriction until end of turn, then the
/// draw; a target that is no longer a player means the spell does nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lasting_rules::about_target_player_this_turn(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    lasting_rules: &[LastingRule {
        text: "Target player can't play lands this turn.",
        rule: LastingRuleKind::CantBePlayedAsLand,
        applies: any_land,
    }],
    ..oracle::TURF_WOUND
};

/// "Can't play lands" (CR 101.2, 305.1): only the land play; a land put onto the battlefield by an effect is not affected (CR 305.4).
fn any_land(_: &dyn Query, _: &Asker, _: Target, _: ObjectId) -> bool {
    true
}
