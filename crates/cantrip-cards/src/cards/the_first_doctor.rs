use cantrip_api::*;
use cantrip_mechanics::{effects, library::search_zone_and_or_library_to_hand, named_card_search, targets, triggers};
use cantrip_oracle as oracle;

/// "Search your library and/or graveyard for a card named TARDIS, reveal it, and put it into your hand. If you search your library this
/// way, shuffle." (CR 701.23, 201.3)
fn find_the_tardis(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (_, ask, rule) = named_card_search!("TARDIS");
    search_zone_and_or_library_to_hand(g, item.controller, item.object, &[Zone::graveyard(item.controller)], ask, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            find_the_tardis,
            "When The First Doctor enters, search your library and/or graveyard for a card named TARDIS, reveal it, and put it into your hand. If you search your library this way, shuffle.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_with_cascade),
            effects::plus_one_counter_on_target,
            "Whenever you cast a spell with cascade, put a +1/+1 counter on target artifact or creature.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE]),
    ],
    ..oracle::THE_FIRST_DOCTOR
};
