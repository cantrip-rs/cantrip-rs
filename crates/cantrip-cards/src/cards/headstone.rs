use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, exile_target, targets};
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard. Draw a card at the beginning of the next turn's upkeep." (CR 406.2, 603.7): the exile, then
/// the delayed draw is set up under the resolving spell's controller. An illegal target stops all of it (CR 608.2b), so no draw
/// is scheduled.
fn exile_then_schedule_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target(g, item, 0);
    g.end_sentence();
    delayed::draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD], exile_then_schedule_draw),
    delayed: &[delayed_trigger(effects::draw_a_card, "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::HEADSTONE
};
