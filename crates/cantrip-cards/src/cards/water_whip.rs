use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return up to two target creatures to their owners' hands. Draw two cards." (CR 608.2b): the targets still legal return
/// together, and the two cards are drawn whatever came back, none chosen included.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effect),
    // "As an additional cost to cast this spell, waterbend {5}." (CR 601.2f, 701.67a-b)
    additional_cost: Some(Cost::waterbend(5, 0)),
    ..oracle::WATER_WHIP
};
