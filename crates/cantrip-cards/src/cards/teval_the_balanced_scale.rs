use cantrip_api::*;
use cantrip_mechanics::{library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Mill three cards. Then you may return a land card from your graveyard to the battlefield tapped." (CR 701.17a, 608.2c): the
/// choice is made after the mill, from the whole graveyard as it left it, a card just milled included; it is not a target, and
/// "you may" lets the player choose none.
fn mill_three_then_may_return_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card_to_the_battlefield_tapped(g, item, 3, select::land_cards(select::up_to(1)))
}

/// "Create a 2/2 black Zombie Druid creature token." (CR 111.1, 701.7a)
fn create_a_zombie_druid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE_DRUID, 1).map(|_| ())
}

/// The Zombie Druid token.
pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DRUID];

/// "Whenever one or more cards leave your graveyard, ...": one trigger for the cards that leave together (CR 603.2c; the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            mill_three_then_may_return_a_land,
            "Whenever Teval attacks, mill three cards. Then you may return a land card from your graveyard to the battlefield tapped.",
        ),
        triggered(
            triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
            create_a_zombie_druid,
            "Whenever one or more cards leave your graveyard, create a 2/2 black Zombie Druid creature token.",
        )
        .once_per_batch(),
    ],
    ..oracle::TEVAL_THE_BALANCED_SCALE
};
