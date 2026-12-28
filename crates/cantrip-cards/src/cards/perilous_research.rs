use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_oracle as oracle;

/// "Draw two cards, then sacrifice a permanent." (CR 121.1, 701.21a, 608.2c): the permanent is chosen after the cards are drawn, any
/// one its controller controls, a land too; with none there is nothing to sacrifice and the cards are drawn all the same.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.end_sentence();
    sacrifice_chosen(g, item.controller, item.object, 1, |_| true).map(drop)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::PERILOUS_RESEARCH };
