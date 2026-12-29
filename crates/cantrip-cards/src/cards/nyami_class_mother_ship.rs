use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{library, targets};
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_oracle as oracle;

const PUT_ONTO_BATTLEFIELD: Question = Question::new(
    "PutLookedAtPermanentOntoBattlefield",
    "put the card you looked at onto the battlefield if it's a permanent card?",
    "If you don't, it goes into your hand",
    "Put it onto the battlefield",
    "Don't",
);

/// "Look at the top card of your library ..." (CR 701.20e, 110.4a, 608.2c), asked whatever the card is.
fn look_at_top_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield_else_hand(g, item, targets::is_permanent_card, Purpose::Ask(&PUT_ONTO_BATTLEFIELD), false)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER,
            look_at_top_permanent,
            "Whenever this Vehicle deals combat damage to a player, look at the top card of your library. If it's a permanent card, you may put it onto the battlefield. If you don't put it onto the battlefield, put it into your hand.",
        ),
        crew(3, "Crew 3"),
    ],
    ..oracle::NYAMI_CLASS_MOTHER_SHIP
};
