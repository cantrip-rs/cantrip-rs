use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent sacrifices a creature of their choice, discards a card, and loses 4 life" (CR 101.4,
/// 608.2c): the three steps in the order written, each one done by every opponent before the next begins (the 2022-04-29 ruling).
/// An opponent who can't do one of them still does the others.
fn each_opponent_sacrifices_discards_and_loses_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_sacrifices_creatures::<1>(g, item)?;
    effects::each_opponent_discards_a_card_and_loses_life::<4>(g, item)
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, sacrifice a creature, discard a card, or pay 4 life." (CR 601.2b)
    additional_choice: &[
        ExtraCost { text: "Sacrifice a creature", cost: Cost::sacrifice(1, targets::filters::creature) },
        ExtraCost { text: "Discard a card", cost: discard_cards(1) },
        ExtraCost { text: "Pay 4 life", cost: Cost::pay_life(4) },
    ],
    abilities: &[triggered(
        THIS_ENTERS,
        each_opponent_sacrifices_discards_and_loses_four,
        "When this creature enters, each opponent sacrifices a creature of their choice, discards a card, and loses 4 life.",
    )],
    ..oracle::DUSK_MANGLER
};
