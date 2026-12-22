use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Lore Weaver",
            "Partner with Lore Weaver (When this creature enters, target player may put Lore Weaver into their hand from their library, then shuffle.)"
        ),
        // Exactly two target lands (CR 601.2c, 602.2b): with fewer than two lands on the battlefield the ability cannot be activated.
        // Untapped are the ones still legal targets as the ability resolves (CR 608.2b). The {T} cost taps this creature (CR 602.2b).
        ability(cost("{T}"), effects::untap_targets, "{T}: Untap two target lands.").targets(&[targets::LAND.between(2, 2)]),
    ],
    ..oracle::LEY_WEAVER
};
