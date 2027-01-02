use cantrip_api::*;
use cantrip_mechanics::{effects, lands, library, select, triggers};
use cantrip_oracle as oracle;

/// "A Demon card" (CR 205.3, 701.23b): the library may be searched and no card found.
const DEMON_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Demon)]).called("Demon");

static SACRIFICE: Question = Question::new(
    "SacrificeBloodSpeaker",
    "sacrifice {source}?",
    "If you do, search your library for a Demon card and put it into your hand",
    "Sacrifice",
    "Don't",
);

/// "You may sacrifice this creature. If you do, search your library for a Demon card, reveal that card, put it into your hand,
/// then shuffle." (CR 701.21a, 118.12, 701.23): asked only while it can be sacrificed; the search follows the sacrifice.
fn may_sacrifice_to_find_a_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.can_sacrifice(you, item.object)
        && effects::ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(you, &[item.object]).is_empty()
    {
        g.end_sentence();
        library::find_to_hand(g, you, item.object, DEMON_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            may_sacrifice_to_find_a_demon,
            "At the beginning of your upkeep, you may sacrifice this creature. If you do, search your library for a Demon card, reveal that card, put it into your hand, then shuffle.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Demon) }>),
            effects::return_this_to_hand,
            "Whenever a Demon you control enters, return this card from your graveyard to your hand.",
        )
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::BLOOD_SPEAKER
};
