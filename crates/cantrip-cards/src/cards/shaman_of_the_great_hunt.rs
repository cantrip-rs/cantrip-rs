use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, triggers};
use cantrip_oracle as oracle;

/// "Draw a card for each creature you control with power 4 or greater." (CR 121.1, 608.2h): counted as the ability resolves.
fn draw_for_each_big_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let big = ferocious::count(g, item.controller) as u32;
    g.draw(item.controller, big);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player_about_it),
            effects::plus_one_counter_on_that_permanent,
            "Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on it.",
        ),
        ability(
            cost("{2}{G/U}{G/U}"),
            draw_for_each_big_creature,
            "Ferocious \u{2014} {2}{G/U}{G/U}: Draw a card for each creature you control with power 4 or greater.",
        ),
    ],
    ..oracle::SHAMAN_OF_THE_GREAT_HUNT
};
