use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature attacks this turn if able. Draw a card." (CR 508.1d, 611.2c, 121.1): the requirement is on the one creature
/// targeted, for the rest of the turn; then the controller draws one card.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    combat::target_creature_attacks_this_turn_if_able(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    lasting_rules: &[LastingRule { text: "Target creature attacks this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    ..oracle::BOILING_BLOOD
};
