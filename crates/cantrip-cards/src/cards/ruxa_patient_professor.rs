use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card with no abilities from your graveyard" (CR 113.3, 115.1): judged on the card as it is in the graveyard.
fn creature_card_with_no_abilities(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if targets::has_no_abilities(q, id))
}

/// "Creatures you control with no abilities" (CR 113.3, 613.4c): judged as the +1/+1 is applied in layer 7c, after layer 6 has given
/// and taken abilities.
fn creatures_you_control_with_no_abilities(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(affected) == q.controller(source) && so_far.is(CardType::Creature) && targets::chars_have_no_abilities(q.cards(), so_far)
}

/// "For each creature you control with no abilities, you may have that creature assign its combat damage as though it weren't
/// blocked." (CR 510.1c), chosen creature by creature as combat damage is assigned.
fn creature_you_control_with_no_abilities(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    statics::creature_you_control(q, asker, creature) && targets::has_no_abilities(q, creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        effects::return_first_target_to_hand,
        "Whenever Ruxa enters or attacks, return target creature card with no abilities from your graveyard to your hand.",
    )
    .targets(&[target(creature_card_with_no_abilities)])],
    statics: &[static_ability(
        Layer::PtModify,
        creatures_you_control_with_no_abilities,
        statics::plus_pt::<1, 1>,
        "Creatures you control with no abilities get +1/+1.",
    )],
    damage_as_though_unblocked: &[creature_you_control_with_no_abilities],
    ..oracle::RUXA_PATIENT_PROFESSOR
};
