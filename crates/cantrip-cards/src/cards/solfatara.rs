use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target player can't play lands this turn. Draw a card at the beginning of the next turn's upkeep." (CR 611.2a, 608.2c, 603.7):
/// the restriction lasts until end of turn, and the draw is a delayed trigger set up as the spell resolves, for the next turn's
/// upkeep (CR 503.1a). A target that is no longer a player means the spell does nothing (CR 608.2b), so no delayed trigger is set.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lasting_rules::about_target_player_this_turn(g, item)?;
    g.end_sentence();
    delayed::draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card at the beginning of the next turn's upkeep.")],
    lasting_rules: &[LastingRule {
        text: "Target player can't play lands this turn.",
        rule: LastingRuleKind::CantBePlayedAsLand,
        applies: any_land,
    }],
    ..oracle::SOLFATARA
};

/// "Can't play lands" (CR 101.2, 305.1): only the land play; a land put onto the battlefield by an effect is not affected (CR 305.4).
fn any_land(_: &dyn Query, _: &Asker, _: Target, _: ObjectId) -> bool {
    true
}
