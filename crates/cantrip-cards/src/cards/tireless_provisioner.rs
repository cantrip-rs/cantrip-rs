use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_oracle as oracle;

/// "Create a Food token or a Treasure token." (CR 111.10a, 111.10b, 608.2d): the ability's controller chooses which as
/// it resolves, and the token is theirs. The labels are Tireless Provisioner's own.
fn make_food_or_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    if choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0 {
        tokens::create_food(g, item.controller)
    } else {
        tokens::create_treasure(g, item.controller)
    }
}

pub static CARD: CardDef = CardDef {
    // "Landfall \u{2014} Whenever a land you control enters, create a Food token or a Treasure token." (CR 207.2c, 603.2):
    // landfall is an ability word with no rules meaning of its own; the ability triggers once for each land that enters
    // under its controller's control, however it enters.
    abilities: &[triggered(
        LANDFALL,
        make_food_or_treasure,
        "Landfall \u{2014} Whenever a land you control enters, create a Food token or a Treasure token.",
    )],
    labels: &["Food token", "Treasure token"],
    ..oracle::TIRELESS_PROVISIONER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD, &tokens::TREASURE];
