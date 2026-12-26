use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, library, select, statics, targets};
use cantrip_oracle as oracle;

/// "Up to two basic Forest cards" (CR 701.23b, 205.4a): fewer than the library has, or none, may be found.
const UP_TO_TWO_BASIC_FORESTS: Selection = Selection::of(select::up_to(2), &[select::basic_land_of_type(Subtype::Forest)]).called("basic Forest");

/// "Search your library for up to two basic Forest cards, reveal them, put them into your hand, then shuffle" (CR 701.23).
fn find_two_basic_forests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, UP_TO_TWO_BASIC_FORESTS, true)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_one_plus_one_per_land_you_control,
        "This creature gets +1/+1 for each land you control.",
    )],
    ..oracle::BRANCH_OF_BOSEIJU
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            find_two_basic_forests,
            "I \u{2014} Search your library for up to two basic Forest cards, reveal them, put them into your hand, then shuffle.",
        ),
        chapter(2, effects::put_first_target_on_top_of_library, "II \u{2014} Put up to one target land card from your graveyard on top of your library.")
            .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.optional()]),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::BOSEIJU_REACHES_SKYWARD
};
