use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, triggers};
use cantrip_oracle as oracle;

/// "Return all other creatures to their owners' hands and you skip your next turn" (CR 400.3, 614.10): every player's creatures, together.
fn return_all_other_creatures_and_skip_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    g.return_to_hand(&others);
    effects::you_skip_your_next_turns::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{U}")),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        return_all_other_creatures_and_skip_your_next_turn,
        "When this creature enters, if it was kicked, return all other creatures to their owners' hands and you skip your next turn.",
    )
    .condition(kicker::was_kicked)],
    ..oracle::WATERSPOUT_ELEMENTAL
};
