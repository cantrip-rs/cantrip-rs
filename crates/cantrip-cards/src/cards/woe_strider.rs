use cantrip_api::*;
use cantrip_mechanics::{escape, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice another creature: Scry 1." (CR 118.3, 701.22): the sacrifice is the cost, paid as the ability is activated.
fn scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::scry(g, item.controller, item.object, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_goat, "When this creature enters, create a 0/1 white Goat creature token."),
        ability(sacrifice(1, targets::filters::another_creature), scry_one, "Sacrifice another creature: Scry 1."),
    ],
    ways: &[escape::way(mana("{3}{B}{B}"), 4, "Escape—{3}{B}{B}, Exile four other cards from your graveyard")],
    enters: Some(escape::escapes_with::<2>),
    ..oracle::WOE_STRIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOAT];
