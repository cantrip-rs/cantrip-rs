use cantrip_api::*;
use cantrip_mechanics::{copy, crew::crew};
use cantrip_oracle as oracle;

const CREW_3: AbilityDef =
    crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)");

/// Crew 3, as the copy's exception adds it (CR 707.9a).
pub static EXCEPTION: CardDef = CardDef { name: "Imposter Mech (copy exception)", abilities: &[CREW_3], ..CardDef::BLANK };

/// "You may have this Vehicle enter as a copy of a creature an opponent controls, except it's a Vehicle artifact with crew 3 and it loses all
/// other card types" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR 608.2d). It has the copied power and toughness, and no
/// subtype of a card type it lost, crewed or not (the ruling).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    copy::enter_as_copy_of_creature_an_opponent_controls(g, entry, |q, values| {
        let vehicle = SubtypeSet::of(&[q.words(entering).subtype(Subtype::Vehicle)]);
        copy::an_artifact_and_nothing_else(q, values, vehicle).with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), abilities: &[CREW_3], ..oracle::IMPOSTER_MECH };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
