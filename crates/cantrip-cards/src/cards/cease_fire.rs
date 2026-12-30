use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target player can't cast creature spells this turn" (CR 101.2, 601.3e): judged of the spell as it would be cast, so an
/// Adventure of a creature card, a sorcery or instant spell, is none.
fn creature_spells(q: &dyn Query, _: &Asker, _: Target, spell: ObjectId) -> bool {
    q.chars(spell).is(CardType::Creature)
}

/// "Target player can't cast creature spells this turn. Draw a card." (CR 608.2b, 611.2a): the rule is made for the target player
/// until the turn ends, then the card's controller draws. Nothing happens if the target is gone.
fn target_player_cant_cast_creature_spells_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lasting_rules::about_target_player_this_turn(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_cant_cast_creature_spells_and_draw),
    lasting_rules: &[LastingRule {
        text: "Target player can't cast creature spells this turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: creature_spells,
    }],
    ..oracle::CEASE_FIRE
};
