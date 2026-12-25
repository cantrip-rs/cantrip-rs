use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, the_ring, triggers};
use cantrip_oracle as oracle;

/// "When Gollum leaves the battlefield, the Ring tempts you." (CR 603.10a, 701.54a): the leave trigger is an ordinary triggered
/// ability, and the Ring tempts on its resolution, so the Ring-bearer is chosen among the creatures left on the battlefield.
/// "{B}, Sacrifice a creature: Return this card from your graveyard to your hand. Activate only as a sorcery." (CR 602.2, 113.6,
/// 701.21a): the graveyard ability is an ordinary activated ability of the card in the graveyard (CR 113.6), sorcery speed,
/// whose cost sacrifices a creature you control and returns this card to hand.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_LEAVES, the_ring::the_ring_tempts_you, "When Gollum leaves the battlefield, the Ring tempts you."),
        ability(cost("{B}").and(sacrifice(1, filters::creature)), effects::return_this_to_hand, "{B}, Sacrifice a creature: Return this card from your graveyard to your hand. Activate only as a sorcery.")
            .from(ZoneKind::Graveyard)
            .sorcery_speed(),
    ],
    ..oracle::GOLLUM_PATIENT_PLOTTER
};
