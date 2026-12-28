use cantrip_api::*;
use cantrip_mechanics::{history, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you sacrificed a Food this turn" (CR 603.4): an intervening if, asked as the end step begins and again as it resolves.
fn you_sacrificed_a_food(q: &dyn Query, asker: &Asker) -> bool {
    history::sacrificed_a_food_this_turn(q, asker.controller)
}

/// "You may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle." (CR 701.23, 701.24)
fn may_fetch_a_basic_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::may_fetch_basic(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_food_token, "When Elanor enters, create a Food token."),
        triggered(
            triggers::YOUR_END_STEP,
            may_fetch_a_basic_land_tapped,
            "At the beginning of your end step, if you sacrificed a Food this turn, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
        )
        .condition(you_sacrificed_a_food),
    ],
    ..oracle::ELANOR_GARDNER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
