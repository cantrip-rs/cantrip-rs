use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, delayed, effects, targets};
use cantrip_oracle as oracle;

fn other_planeswalker_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != asker.source
        && q.is_on_battlefield(id)
        && q.controller(id) == asker.controller
        && q.chars(id).is(CardType::Planeswalker))
}

/// "... phase out at the beginning of the next end step" (CR 603.7): the targets still legal as this resolves, together then.
fn phase_out_later(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let planeswalkers = targets::legal_objects(g, item);
    if !planeswalkers.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &planeswalkers);
    }
    Ok(())
}

fn they_phase_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let planeswalkers = g.event_objects(item).to_vec();
    g.phase_out(&planeswalkers);
    Ok(())
}

/// "Target artifact you control becomes a 9/9 Construct artifact creature and gains vigilance, indestructible, and 'This
/// creature can't be blocked.'" (CR 205.1b, 613.1), with no duration (CR 611.2a). "Construct" replaces the creature types it
/// had, and is read through the words of Vronos (CR 612).
fn a_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let construct = g.words(item.object).subtype(Subtype::Construct);
    let animation = Animation {
        power: 9,
        toughness: 9,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[construct],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::of(&[Keyword::Vigilance, Keyword::Indestructible, Keyword::CantBeBlocked]),
        ability: None,
    };
    animate(g, item.object, artifact, &animation, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), phase_out_later, "+1: Up to two other target planeswalkers you control phase out at the beginning of the next end step.")
            .targets(&[target(other_planeswalker_you_control).between(0, 2)]),
        ability(
            loyalty(-2),
            effects::return_each_target_to_hand,
            "\u{2212}2: For each opponent, return up to one target nonland permanent that player controls to its owner's hand.",
        )
        .targets(&[targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT
            .labelled("Nonland permanent {player} controls to return to its owner's hand")]),
        ability(
            loyalty(-7),
            a_construct,
            "\u{2212}7: Target artifact you control becomes a 9/9 Construct artifact creature and gains vigilance, indestructible, and \"This creature can't be blocked.\"",
        )
        .targets(&[targets::ARTIFACT_YOU_CONTROL]),
    ],
    delayed: &[delayed_trigger(
        they_phase_out,
        "Up to two other target planeswalkers you control phase out at the beginning of the next end step.",
    )],
    ..oracle::VRONOS_MASKED_INQUISITOR
};
