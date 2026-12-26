use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "I — Mill five cards." (CR 701.17a)
fn mill_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 5);
    Ok(())
}

/// "II — Return all land cards from your graveyard to the battlefield tapped." (CR 603.6a, 110.5b)
fn return_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::return_all_land_cards_from_graveyard_tapped(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, mill_five, "I \u{2014} Mill five cards."),
        chapter(2, return_lands, "II \u{2014} Return all land cards from your graveyard to the battlefield tapped."),
        chapter(
            3,
            effects::first_target_gains_trample_and_grows_by_your_lands,
            "III \u{2014} Until end of turn, another target creature you control gains trample and gets +X/+X, where X is the number of lands you control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::SUMMON_TITAN
};
