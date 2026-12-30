use cantrip_api::*;
use cantrip_mechanics::{delayed::draw_at_next_turns_upkeep, destroy_target, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. Draw a card at the beginning of the next turn's upkeep." (CR 603.7): the draw comes
/// whether or not the permanent was destroyed.
fn destroy_and_draw_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], destroy_and_draw_next_upkeep),
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::MYSTIC_MELTING
};
