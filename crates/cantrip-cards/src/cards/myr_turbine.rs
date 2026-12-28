use cantrip_api::*;
use cantrip_mechanics::{lands, library, select, tokens, untapped_subtype_you_control};
use cantrip_oracle as oracle;

const MYR_CREATURE_CARD: Selection = Selection::of(select::up_to(1), &[select::CREATURE, select::subtype_card(Subtype::Myr)]).called("Myr creature");

/// "Search your library for a Myr creature card, put it onto the battlefield, then shuffle" (CR 701.23, 701.24): "Myr" is
/// read through the source's words (CR 612.2), and a noncreature Myr card is no choice.
fn search_for_a_myr_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, MYR_CREATURE_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, |g, item| tokens::create(g, item.controller, &tokens::MYR, 1).map(drop), "{T}: Create a 1/1 colorless Myr artifact creature token."),
        // The five may have come under their controller's control this turn (CR 302.6; the ruling).
        ability(
            cost("{T}").and(tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Myr) }>)),
            search_for_a_myr_creature,
            "{T}, Tap five untapped Myr you control: Search your library for a Myr creature card, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::MYR_TURBINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];
