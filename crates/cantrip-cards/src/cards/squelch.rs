use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target activated ability. (Mana abilities can't be targeted.) Draw a card." (CR 701.6a, 605.3b, 121.1): the card is drawn
/// also when the ability can't be countered; with its one target gone the spell doesn't resolve and nothing is drawn (CR 608.2b).
fn counter_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[target(targets::activated_ability_filter)], counter_then_draw), ..oracle::SQUELCH };
