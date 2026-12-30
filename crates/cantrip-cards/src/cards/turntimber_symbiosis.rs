use cantrip_api::*;
use cantrip_mechanics::{choose, library, mana, select, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top seven cards of your library. You may put a creature card from among them onto the battlefield. If that card
/// has mana value 3 or less, it enters with three additional +1/+1 counters on it. Put the rest on the bottom of your library in a
/// random order." The mana value asked for is the card's as it lies in the library: a double-faced card's is its front face's
/// (CR 712.6a), an {X} in it is 0 (CR 202.3e), and what the creature enters as a copy of has no say (the rulings). The counters
/// are part of how it enters (CR 614.1c).
fn look_at_seven_for_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 7);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), select::CREATURE_CARD)?;
    if let Some(&card) = chosen.first() {
        let additional: &[(CounterKind, i32)] = if g.mana_value(card) <= 3 { &[(CounterKind::PlusOne, 3)] } else { &[] };
        g.put_onto_battlefield_with_counters(card, you, false, additional)?;
        g.end_sentence();
    }
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

/// Turntimber, Serpentine Wood: "As this land enters, you may pay 3 life. If you don't, it enters tapped." (CR 614.1d) and
/// "{T}: Add {G}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    ..oracle::TURNTIMBER_SERPENTINE_WOOD
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], look_at_seven_for_a_creature),
    back: Some(&BACK),
    ..oracle::TURNTIMBER_SYMBIOSIS
};
