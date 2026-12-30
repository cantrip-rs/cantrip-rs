use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature must be blocked this turn if able. Draw a card." (CR 509.1c, 611.2c, 121.1): the requirement is on the one
/// creature targeted, for the rest of the turn; then the controller draws one card.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    combat::target_creature_must_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    lasting_rules: &[LastingRule { text: "Target creature must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::IRRESISTIBLE_PREY
};
