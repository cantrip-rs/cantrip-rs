use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// "{G}: Return a tapped land you control to its owner's hand." (CR 400.3). The land is chosen as the ability resolves, not
/// targeted, from the tapped lands its controller controls then (CR 608.2d); none is chosen when there are no tapped lands.
fn return_a_tapped_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let tapped: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && g.obj(id).tapped).collect();
    if let Some(&land) = choose::select(g, player, item.object, Purpose::ReturnToHand, tapped, select::cards(select::exactly(1)))?.first() {
        g.return_to_hand(&[land]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{1}{R}, Discard a land card: This creature deals 2 damage to any target." (CR 120.3, 602.2, 701.9).
        ability(cost("{1}{R}").and(discard(1, targets::filters::land)), effects::damage_first_target::<2>, "{1}{R}, Discard a land card: This creature deals 2 damage to any target.")
            .targets(&[targets::ANY]),
        ability(cost("{G}"), return_a_tapped_land, "{G}: Return a tapped land you control to its owner's hand."),
    ],
    ..oracle::LIVING_TWISTER
};
