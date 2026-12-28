use cantrip_api::*;
use cantrip_mechanics::{choose, lands, library, permanents_with_subtype_you_control, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top nine cards of your library. You may put a Gate card from among them onto the battlefield. Then if you
/// control nine or more Gates, put the rest into your hand. Otherwise, put the rest on the bottom of your library in a random
/// order." (CR 701.20e, 608.2c, 608.2h, 612.2): the Gates are counted after the chosen one has entered, "Gate" read through
/// the words of Keene's text. The cards looked at that were not put onto the battlefield all go one way.
fn look_for_a_gate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 9);
    g.look_at(you, &looked);
    let rule = select::cards(select::up_to(1)).with(select::subtype_card(Subtype::Gate)).called("Gate");
    let gate = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), rule)?;
    if let Some(&gate) = gate.first() {
        g.put_onto_battlefield(gate, you, false)?;
    }
    g.end_sentence();
    if permanents_with_subtype_you_control(g, you, lands::word(g, item.object, lands::sub(Subtype::Gate))) >= 9 {
        let rest: Vec<ObjectId> = looked.iter().copied().filter(|&card| is_live(g, card) && g.obj(card).zone == Zone::library(you)).collect();
        g.return_to_hand(&rest);
    } else {
        library::rest_to_bottom_in_random_order(g, you, &looked);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward_life::<9>("Ward\u{2014}Pay 9 life."),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            look_for_a_gate,
            "Whenever Nine-Fingers Keene deals combat damage to a player, look at the top nine cards of your library. You may put a Gate card from among them onto the battlefield. Then if you control nine or more Gates, put the rest into your hand. Otherwise, put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::NINE_FINGERS_KEENE
};
