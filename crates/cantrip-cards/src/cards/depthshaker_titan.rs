use cantrip_api::*;
use cantrip_mechanics::{animate, delayed, melee, statics, targets, triggers, Animation};
use cantrip_oracle as oracle;

/// "Any number of target noncreature artifacts you control become 3/3 artifact creatures. Sacrifice them at the beginning of the
/// next end step." (CR 205.1b, 613.1d, 613.4b, 603.7c): no duration, so they stay creatures; the sacrifice is of the objects
/// that became creatures, by this ability's controller, who can't sacrifice one they no longer control (CR 701.21a). An illegal
/// target is skipped (CR 608.2b).
fn animate_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = targets::legal_objects(g, item);
    if artifacts.is_empty() {
        return Ok(());
    }
    let creature = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    instruction(g, |g| {
        for &artifact in &artifacts {
            animate(g, item.object, artifact, &creature, Duration::Indefinite);
        }
    });
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 1, &artifacts);
    Ok(())
}

/// "Each artifact creature you control has melee, trample, and haste." (CR 613.1f, 702.121a): one effect.
fn have_melee_trample_and_haste(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::grant_delayed_ability(view, source, chars);
    statics::have_trample_and_haste(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        animate_them,
        "When this creature enters, any number of target noncreature artifacts you control become 3/3 artifact creatures. Sacrifice them at the beginning of the next end step.",
    )
    .targets(&[up_to(TargetSpec::ANY_NUMBER, targets::noncreature_artifact_you_control)])],
    delayed: &[melee::TRIGGER, delayed::SACRIFICE_CREATED],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_artifact_creatures,
        have_melee_trample_and_haste,
        "Each artifact creature you control has melee, trample, and haste.",
    )],
    ..oracle::DEPTHSHAKER_TITAN
};
