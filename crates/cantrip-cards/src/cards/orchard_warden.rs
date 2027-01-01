use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

const GAIN: Question = Question::new("GainLife", "gain life equal to that creature's toughness?", "As much life as its toughness", "Gain life", "Don't gain life");

/// "Another Treefolk creature you control enters" (CR 603.6a): a permanent that is both a Treefolk and a creature.
fn another_treefolk_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Treefolk) }>(q, me, event)?;
    matches!(fired.subject, Target::Object(id) if q.chars(id).is(CardType::Creature)).then_some(fired)
}

/// "You may gain life equal to that creature's toughness." (CR 608.2d, 608.2h): the toughness as the ability resolves, or as it
/// last was.
fn may_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN))? {
        effects::gain_life_equal_to_subject_toughness(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_treefolk_creature_you_control_enters),
        may_gain_its_toughness,
        "Whenever another Treefolk creature you control enters, you may gain life equal to that creature's toughness.",
    )],
    ..oracle::ORCHARD_WARDEN
};
