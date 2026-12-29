use cantrip_api::*;
use cantrip_mechanics::{domain, lands, pump, targets, tokens, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// I: "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle." (CR 701.23).
fn fetch_a_basic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

/// III: "Domain \u{2014} Target creature you control gets +X/+X and gains trample until end of turn, where X is the number of basic
/// land types among lands you control." (CR 207.2c, 608.2h): X is counted as the ability resolves; one sentence, so one
/// instruction.
fn domain_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = domain::count(g, item.controller) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
        trample_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

/// Read ahead is a core keyword (CR 702.155).
pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, fetch_a_basic, "I \u{2014} Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        chapter(2, tokens::create_a_saproling, "II \u{2014} Create a 1/1 green Saproling creature token."),
        chapter(3, domain_pump, "III \u{2014} Domain \u{2014} Target creature you control gets +X/+X and gains trample until end of turn, where X is the number of basic land types among lands you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::THE_WEATHERSEED_TREATY
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
