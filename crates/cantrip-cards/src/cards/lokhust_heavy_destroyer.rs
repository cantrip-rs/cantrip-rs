use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::each_player_sacrifices_creatures::<1>,
            "Enmitic Exterminator \u{2014} When this creature enters, each player sacrifices a creature of their choice.",
        ),
        unearth::ability(mana("{5}{B}{B}{B}"), "Unearth {5}{B}{B}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::LOKHUST_HEAVY_DESTROYER
};
