use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target non-Human creature you control" (CR 115.1, 109.5, 205.3m): the type read through the words of this card (CR 612.2).
fn non_human_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_not_of_subtype::<{ lands::sub(Subtype::Human) }>(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "Choose one or both —" (CR 700.2): each mode has its own target and they are carried out in the order printed (CR 608.2c); a
/// target that is no longer legal leaves the other mode to happen (CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets_and_gains_indestructible::<1, 1>, "Target Human creature you control gets +1/+1 and gains indestructible until end of turn.")
        .targets(&[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>)]),
    mode(effects::target_creature_gets_and_gains_indestructible::<1, 1>, "Target non-Human creature you control gets +1/+1 and gains indestructible until end of turn.")
        .targets(&[target(non_human_creature_you_control)]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FIGHT_AS_ONE };
