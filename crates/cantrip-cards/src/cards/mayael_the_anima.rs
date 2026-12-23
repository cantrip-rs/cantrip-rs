use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "{3}{R}{G}{W}, {T}: Look at the top five cards of your library. You may put a creature card with power 5 or greater from among
/// them onto the battlefield. Put the rest on the bottom of your library in any order." (CR 608.2c, 401.4): a smaller library shows
/// what it has (CR 609.3); the card chosen enters untapped under the player's control, and
/// choosing none is declining. The rest go to the bottom in the order the player arranges them.
fn look_at_top_five_put_power_5_or_greater_creature_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::CREATURE_CARD.with(select::power_at_least(5));
    library::look_at_top_onto_battlefield_select(g, item.controller, item.object, 5, rule, false, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}{G}{W}").and(TAP),
        look_at_top_five_put_power_5_or_greater_creature_onto_battlefield,
        "{3}{R}{G}{W}, {T}: Look at the top five cards of your library. You may put a creature card with power 5 or greater from among them onto the battlefield. Put the rest on the bottom of your library in any order.",
    )],
    ..oracle::MAYAEL_THE_ANIMA
};
