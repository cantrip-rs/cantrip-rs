use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice it and create that many Treasure tokens" (CR 701.21a, 111.10a): the Vehicle itself is sacrificed, then as many Treasures
/// as the combat damage it dealt (the trigger's amount) are created under its controller, all in one event, whether or not it could
/// still be sacrificed.
fn sacrifice_it_and_create_that_many_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.sacrifice(item.controller, &[item.object]);
    tokens::create_that_many_treasures(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            sacrifice_it_and_create_that_many_treasures,
            "When RMS Titanic deals combat damage to a player, sacrifice it and create that many Treasure tokens.",
        ),
        crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::RMS_TITANIC
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
