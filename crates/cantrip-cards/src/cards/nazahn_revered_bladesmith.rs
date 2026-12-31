use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Search your library for an Equipment card and reveal it. If you reveal a card named Hammer of Nazahn this way, put it onto the
/// battlefield. Otherwise, put that card into your hand. Then shuffle." (CR 701.23, 701.20a): the card found is revealed wherever it
/// goes, the search may find none (CR 701.23b), and the library is shuffled either way.
fn search_for_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Hand, select::EQUIPMENT_CARD)?;
    if let Some(&card) = found.first() {
        g.reveal(you, &[card]);
        let hammer = g.card_id(&super::hammer_of_nazahn::CARD);
        if library::object_has_name(g, card, hammer) {
            g.put_onto_battlefield_by(card, you, false, you)?;
        } else {
            library::put_found_into_hand(g, you, &[card], true);
        }
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_equipment,
            "When Nazahn enters, search your library for an Equipment card and reveal it. If you reveal a card named Hammer of Nazahn this way, put it onto the battlefield. Otherwise, put that card into your hand. Then shuffle.",
        ),
        triggered(
            triggers::EQUIPPED_CREATURE_YOU_CONTROL_ATTACKS,
            effects::may_tap_first_target,
            "Whenever an equipped creature you control attacks, you may tap target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::NAZAHN_REVERED_BLADESMITH
};
