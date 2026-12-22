use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield, then shuffle." (CR 701.23a): untapped.
fn fertile_footsteps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, false)
}

pub static FERTILE_FOOTSTEPS_CARD: CardDef = CardDef {
    spell: spell(&[], fertile_footsteps),
    ..oracle::FERTILE_FOOTSTEPS
};

/// "Beanstalk Giant's power and toughness are each equal to the number of lands you control." (CR 613.4a, 604.3): a
/// characteristic-defining ability, so it applies in every zone, as Dakkon Blackblade's does.
pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Beanstalk Giant's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    adventure: Some(&FERTILE_FOOTSTEPS_CARD),
    ..oracle::BEANSTALK_GIANT
};

pub static EXTRA: &[&CardDef] = &[&FERTILE_FOOTSTEPS_CARD];
