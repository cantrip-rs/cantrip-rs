use cantrip_api::*;
use cantrip_mechanics::{choose, lands, library, permanents_with_subtype_you_control, pump, select, statics, targets, tokens};
use cantrip_oracle as oracle;

const SWAMP_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Swamp)]).called("Swamp");

/// +1: "Search your library for a Swamp card, reveal it, put it into your hand, then shuffle." (CR 701.23): basic or not.
fn find_a_swamp(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, SWAMP_CARD, true)?;
    Ok(())
}

/// −3: "Target creature gets +X/+X or -X/-X until end of turn, where X is the number of Swamps you control." (CR 608.2d, 608.2h):
/// which of the two is chosen, and the Swamps are counted, as this resolves.
fn plus_or_minus_your_swamps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let minus = choose::option(g, item.controller, item.object, item.ability.card, 0..2)? == 1;
    let swamp = g.words(item.object).subtype(Subtype::Swamp);
    let count = permanents_with_subtype_you_control(&*g, item.controller, swamp) as i32;
    let x = if minus { -count } else { count };
    pump(g, item.object, creature, x, x);
    Ok(())
}

/// −6: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// The emblem gives each Swamp its controller controls the mana ability (CR 114.4, 613.1f).
pub static EMBLEM: CardDef = CardDef {
    name: "Liliana of the Dark Realms emblem",
    has_cost: false,
    delayed: &[mana_ability(TAP, add_n(Mana::B, 4), "{T}: Add {B}{B}{B}{B}.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Swamp) }>,
        statics::grant_delayed_ability,
        "Swamps you control have '{T}: Add {B}{B}{B}{B}.'",
    )],
    text: "Swamps you control have '{T}: Add {B}{B}{B}{B}.'",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), find_a_swamp, "+1: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle."),
        ability(
            loyalty(-3),
            plus_or_minus_your_swamps,
            "\u{2212}3: Target creature gets +X/+X or -X/-X until end of turn, where X is the number of Swamps you control.",
        )
        .targets(&[targets::CREATURE]),
        ability(loyalty(-6), emblem, "\u{2212}6: You get an emblem with \"Swamps you control have '{T}: Add {B}{B}{B}{B}.'\""),
    ],
    labels: &["+X/+X", "-X/-X"],
    ..oracle::LILIANA_OF_THE_DARK_REALMS
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
