use cantrip_api::*;
use cantrip_mechanics::library::{Find, search_to_battlefield};
use cantrip_mechanics::greatest_power;
use cantrip_mechanics::next_creature_counter;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// I: "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle" (CR 701.23).
fn crescent_fang(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_to_battlefield(g, item.controller, item.object, Find::ONE, true, lands::is_basic_land_card)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, crescent_fang, "I \u{2014} Crescent Fang \u{2014} Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        chapter(2, next_creature_counter::chapter, "II \u{2014} Heavenward Howl \u{2014} When you next cast a creature spell this turn, that creature enters with an additional +1/+1 counter on it."),
        chapter(3, |g, item| greatest_power::draw_if_you_control_a_greatest_power_creature(g, item, 1), "III \u{2014} Ecliptic Growl \u{2014} Draw a card if you control the creature with the greatest power or tied for the greatest power."),
    ],
    delayed: &[next_creature_counter::DELAYED],
    granted_replacements: &[next_creature_counter::ENTERS_WITH_A_COUNTER.text("that creature enters with an additional +1/+1 counter on it.")],
    ..oracle::SUMMON_FENRIR
};
