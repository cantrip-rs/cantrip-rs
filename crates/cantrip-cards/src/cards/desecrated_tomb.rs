use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 black Bat creature token with flying" (CR 111.1).
fn create_a_bat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BAT, 1).map(|_| ())
}

/// "Whenever one or more creature cards leave your graveyard, create a 1/1 black Bat creature token with flying." One trigger for
/// the cards that leave together (once per batch), and one Bat however many left (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_card_leaves_your_graveyard),
        create_a_bat,
        "Whenever one or more creature cards leave your graveyard, create a 1/1 black Bat creature token with flying.",
    )
    .once_per_batch()],
    ..oracle::DESECRATED_TOMB
};

pub static EXTRA: &[&CardDef] = &[&tokens::BAT];
