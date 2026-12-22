use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_BEGINNING_OF_COMBAT;
use cantrip_mechanics::{effects, partner_with, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Rhoda, Geist Avenger",
            "Partner with Rhoda, Geist Avenger (When this creature enters, target player may put Rhoda into their hand from their library, then shuffle.)"
        ),
        // "At the beginning of each combat, tap up to one target creature." (CR 506.1, 701.26a): each combat, the controller of
        // Timin chooses up to one creature, on either player's turn; that creature is tapped as the ability resolves if still there.
        triggered(
            EACH_BEGINNING_OF_COMBAT,
            effects::tap_targets,
            "At the beginning of each combat, tap up to one target creature.",
        )
        .targets(&[targets::CREATURE.between(0, 1)]),
    ],
    ..oracle::TIMIN_YOUTHFUL_GEIST
};
