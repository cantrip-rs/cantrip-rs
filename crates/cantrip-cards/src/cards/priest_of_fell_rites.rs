use cantrip_api::*;
use cantrip_mechanics::{effects, targets, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The Priest is sacrificed as part of the cost, and the target was chosen while it was still on the battlefield, so it is
        // never the card returned (CR 400.7). Nothing returns when the target is no longer legal (CR 608.2b).
        ability(cost("{T}").and(life(3)).and(SACRIFICE_THIS), effects::return_first_target_to_battlefield, "{T}, Pay 3 life, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.")
            .sorcery_speed()
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        unearth::ability(mana("{3}{W}{B}"), "Unearth {3}{W}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::PRIEST_OF_FELL_RITES
};
