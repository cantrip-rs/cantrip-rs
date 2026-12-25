use cantrip_api::*;
use cantrip_mechanics::monarch;
use cantrip_mechanics::triggers::{AN_OPPONENT_ATTACKS_YOU, THIS_ENTERS};
use cantrip_oracle as oracle;

/// Dealt by the permanent, equal to the number of cards in that player's hand as the ability resolves.
fn burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(p) = item.subject {
        let cards = cantrip_mechanics::effects::damage_for_cards_in_hand(g, p);
        g.damage(item.object, Target::Player(p), cards);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, cantrip_mechanics::effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(AN_OPPONENT_ATTACKS_YOU, burn, "Whenever an opponent attacks you while you're the monarch, this creature deals damage to that player equal to the number of cards in their hand.")
            .condition(monarch::you_are_the_monarch),
    ],
    ..oracle::EMBERWILDE_CAPTAIN
};
