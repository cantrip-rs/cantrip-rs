use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Draw a card and put a +1/+1 counter on this creature." (CR 121.1, 122.1, 608.2c): the counter goes on this creature while it is
/// still on the battlefield, and the card is drawn whatever became of it (CR 400.7).
fn draw_a_card_and_put_a_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    effects::plus_one_counter_on_this(g, item)
}

/// "At the beginning of your end step, create a tapped Powerstone token." (CR 603.2, 111.10h)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_END_STEP,
            |g, item| tokens::create_tapped_powerstone(g, item.controller),
            "At the beginning of your end step, create a tapped Powerstone token.",
        ),
        ability(cost("{6}"), draw_a_card_and_put_a_counter_on_this, "{6}: Draw a card and put a +1/+1 counter on this creature."),
    ],
    ..oracle::GEOLOGY_ENTHUSIAST
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
