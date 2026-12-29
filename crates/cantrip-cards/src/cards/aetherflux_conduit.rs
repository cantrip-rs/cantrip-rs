use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "You get an amount of {E} equal to the amount of mana spent to cast that spell." (CR 107.14, 601.2h): all mana paid for it, additional
/// costs included; a spell cast for no mana gives none.
fn energy_for_the_mana_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(spell) = item.subject {
        let spent = g.obj(spell).spent.total();
        g.change_energy(item.controller, spent as i32);
    }
    Ok(())
}

/// "Draw seven cards. You may cast any number of spells from your hand without paying their mana costs." (CR 608.2g, 118.9): cast one
/// after another as this resolves, from the hand as the draw left it.
fn draw_seven_then_cast_from_hand_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 7);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    choose::cast_any_number_free(g, you, item.object, &hand)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_about_it),
            energy_for_the_mana_spent,
            "Whenever you cast a spell, you get an amount of {E} (energy counters) equal to the amount of mana spent to cast that spell.",
        ),
        ability(
            TAP.and(Cost::pay_energy(50)),
            draw_seven_then_cast_from_hand_free,
            "{T}, Pay fifty {E}: Draw seven cards. You may cast any number of spells from your hand without paying their mana costs.",
        ),
    ],
    ..oracle::AETHERFLUX_CONDUIT
};
